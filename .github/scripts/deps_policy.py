"""Dependency gate: pure policy functions and a read-only gh API adapter."""

import base64
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import tomllib
from urllib.parse import quote


CLASSES = ("manual", "security", "auto")
TEST = re.compile(r"#\[(?:tokio::)?test\]|\b(?:it|test)\s*\(")
SUPPRESSION = re.compile(
    r"#\[\s*(?:ignore|allow)\b|\.\s*(?:skip|only)\s*\("
    r"|oxlint-disable|@ts-ignore|@ts-expect-error"
)


def version(value):
    if not isinstance(value, str) or not re.fullmatch(r"v?\d+(?:\.\d+)*", value):
        return None
    return tuple(int(part) for part in value.removeprefix("v").split("."))


def classify(pr, updates, group, app_login):
    author = pr["user"]["login"]
    if author not in ("dependabot[bot]", app_login):
        return "none", "Not an update-bot pull request."
    if author == app_login:
        if pr["head"]["ref"] == "chore/refresh-npm-lockfile":
            return "auto", "Scheduled npm lockfile refresh."
        return "manual", "App updates outside the lockfile refresh need review."
    if not updates:
        labels = {label["name"] for label in pr.get("labels", [])}
        for kind in CLASSES:
            if f"deps:{kind}" in labels:
                return kind, "Keeping the existing dependency classification."
        return "manual", "No dependency metadata or previous classification."
    if group.endswith("-security"):
        return "security", "Security dependency update."
    if any(
        u["dependencyName"] == "typst"
        or u["dependencyName"].startswith("typst-")
        or u["dependencyName"].endswith("techarohq/anubis")
        for u in updates
    ):
        return "manual", "Typst and Anubis updates need review."
    if any(u.get("updateType") == "version-update:semver-major" for u in updates):
        return "manual", "Major dependency updates need review."
    for update in updates:
        old, new = version(update.get("prevVersion")), version(update.get("newVersion"))
        if old is None or new is None:
            return "manual", "Dependency versions are not numeric."
        direct = update.get("dependencyType")
        if direct not in ("direct:production", "direct:development", "indirect"):
            return "manual", "Dependency directness is unknown."
        if direct != "indirect" and (
            (old[0] == 0 and new[0] == 0 and old[:2] != new[:2])
            or old[:2] == (0, 0)
            or new[:2] == (0, 0)
        ):
            return "manual", "Breaking direct 0.x dependency update."
        if old[0] != new[0]:
            return "manual", "Major dependency updates need review."
    return "auto", "Compatible dependency update."


def protected(path):
    p = PurePosixPath(path)
    if p.parts[0] in (".github", "deploy") or p.name == "Dockerfile":
        return True
    if path in {
        "docker-compose.yml", "backend/deny.toml", "frontend/.oxlintrc.json",
        "frontend/scripts/bundle-budget.mjs", "frontend/nginx.conf",
        "frontend/security-headers.conf", "backend/src/einvoice.rs",
    }:
        return True
    if path.startswith(("backend/vendor/", "frontend/src/template/", "backend/src/einvoice/")):
        return True
    if p.parent == PurePosixPath("frontend") and p.suffix == ".html":
        return True
    if path.startswith("backend/src/"):
        return path.removeprefix("backend/src/").startswith(
            ("mollie", "store", "withdrawal", "receipt", "free", "service_tokens")
        )
    return False


def size_exempt(path):
    return PurePosixPath(path).name in ("Cargo.lock", "package-lock.json") or path == "docs/openapi.yaml"


def dependency_names(path, text):
    """Parse full manifests, including workspace and target-specific dependencies."""
    if not text:
        return set()
    cargo = PurePosixPath(path).name == "Cargo.toml"
    data = tomllib.loads(text) if cargo else json.loads(text)
    sections = (
        {"dependencies", "dev-dependencies", "build-dependencies"}
        if cargo else
        {"dependencies", "devDependencies", "optionalDependencies", "peerDependencies"}
    )
    names = set()

    def visit(node):
        if not isinstance(node, dict):
            return
        for key, value in node.items():
            if key in sections and isinstance(value, dict):
                for name, spec in value.items():
                    names.add(name)
                    if cargo and isinstance(spec, dict) and "package" in spec:
                        names.add(spec["package"])
            elif cargo:
                visit(value)

    visit(data)
    return names


def own_commit(commit, bot):
    # A mapped author alone is just an e-mail address and is spoofable.
    return (
        (commit.get("author") or {}).get("login") == bot
        and (commit.get("committer") or {}).get("login") in (bot, "web-flow")
        and commit.get("commit", {}).get("verification", {}).get("verified") is True
    )


def repair_limit(commits):
    paths, changed, tests = set(), 0, 0
    for commit in commits:
        files = commit["files"]
        if sum(f["additions"] + f["deletions"] for f in files) != commit["stats"]["total"]:
            return "Commit file data is incomplete."
        for file in files:
            path = file["filename"]
            previous = file.get("previous_filename", path)
            if protected(path) or protected(previous):
                return "Repair touches a protected path."
            if not (size_exempt(path) and size_exempt(previous)):
                paths.add(path)
                changed += file["additions"] + file["deletions"]
            if len(paths) > 10:
                return "Repair exceeds the 10-file limit."
            if changed > 200:
                return "Repair exceeds the 200-line limit."
            patch = file.get("patch", "")
            added = [line[1:] for line in patch.splitlines() if line.startswith("+")]
            removed = [line[1:] for line in patch.splitlines() if line.startswith("-")]
            if len(added) != file["additions"] or len(removed) != file["deletions"]:
                return "Commit patch data is incomplete."
            if any(SUPPRESSION.search(line) for line in added):
                return "Repair adds a test or lint suppression."
            tests += sum(bool(TEST.search(line)) for line in added)
            tests -= sum(bool(TEST.search(line)) for line in removed)
            if PurePosixPath(path).name in ("Cargo.toml", "package.json"):
                before, after = file["before"], file["after"]
                if dependency_names(path, after) - dependency_names(path, before):
                    return "Repair introduces a new dependency."
    if tests < 0:
        return "Repair removes more tests than it adds."
    return None


def decide(pr, updates, group, app_login, commits, action):
    kind, reason = classify(pr, updates, group, app_login)
    if kind == "none":
        return kind, "success", reason
    if all(own_commit(commit, pr["user"]["login"]) for commit in commits):
        return kind, "success", reason
    if action != "synchronize" and any(
        label["name"] == "deps:approved" for label in pr.get("labels", [])
    ):
        return kind, "success", "A maintainer approved the repair."
    failure = repair_limit([c for c in commits if not own_commit(c, pr["user"]["login"])])
    return kind, "failure" if failure else "success", failure or "Repair stays within all limits."


def api(endpoint, paginate=False):
    command = ["gh", "api", endpoint]
    if paginate:
        command += ["--paginate", "--slurp"]
    return json.loads(subprocess.check_output(command, text=True))


def manifest(repo, sha, path):
    data = api(f"repos/{repo}/contents/{quote(path, safe='/')}?ref={quote(sha, safe='')}")
    if data["encoding"] != "base64" or data["type"] != "file":
        raise ValueError("Manifest content is unavailable.")
    return base64.b64decode(data["content"], validate=False).decode("utf-8")


def load_commits(repo, pr, bot):
    summaries = [
        commit for page in api(f"repos/{repo}/pulls/{pr['number']}/commits?per_page=100", True)
        for commit in page
    ]
    if len(summaries) != pr["commits"] or not summaries or summaries[-1]["sha"] != pr["head"]["sha"]:
        raise ValueError("Pull request commit data is incomplete.")
    commits = []
    for summary in summaries:
        pages = api(f"repos/{repo}/commits/{summary['sha']}?per_page=100", True)
        commit = dict(pages[0])
        commit["files"] = [file for page in pages for file in page["files"]]
        if not own_commit(commit, bot):
            if len(commit["parents"]) != 1:
                raise ValueError("Repair merge commits need manual approval.")
            for file in commit["files"]:
                if PurePosixPath(file["filename"]).name in ("Cargo.toml", "package.json"):
                    file["before"] = "" if file["status"] == "added" else manifest(
                        repo, commit["parents"][0]["sha"],
                        file.get("previous_filename", file["filename"]),
                    )
                    file["after"] = "" if file["status"] == "removed" else manifest(
                        repo, commit["sha"], file["filename"],
                    )
        commits.append(commit)
    return commits


def main():
    # Start fail-closed so API/metadata errors still produce a usable required status.
    result = ("manual", "failure", "Policy data could not be verified.")
    try:
        repo, number = os.environ["REPO"], os.environ["PR"]
        pr = api(f"repos/{repo}/pulls/{number}")
        if pr["head"]["sha"] != os.environ["HEAD_SHA"]:
            raise ValueError("Pull request head changed.")
        app_login = os.environ["APP_LOGIN"]
        updates = json.loads(os.environ.get("UPDATES") or "[]")
        if not isinstance(updates, list):
            raise ValueError("Dependency metadata is not a list.")
        kind, reason = classify(pr, updates, os.environ.get("GROUP", ""), app_login)
        result = (kind, "failure", "Policy data could not be verified.")
        approved = os.environ["ACTION"] != "synchronize" and any(
            label["name"] == "deps:approved" for label in pr.get("labels", [])
        )
        if kind == "none" or approved:
            result = (kind, "success", reason if kind == "none" else "A maintainer approved the repair.")
        else:
            commits = load_commits(repo, pr, pr["user"]["login"])
            result = decide(pr, updates, os.environ.get("GROUP", ""), app_login, commits, os.environ["ACTION"])
    except (KeyError, TypeError, ValueError, IndexError, subprocess.CalledProcessError):
        pass
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        for key, value in zip(("class", "gate", "reason"), result):
            output.write(f"{key}={value}\n")


if __name__ == "__main__":
    main()
