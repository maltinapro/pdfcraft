#!/usr/bin/env python3
"""Checks and updates the vendored Typst packages in backend/vendor/typst-packages.

Dependabot cannot see them (they come from https://github.com/typst/packages, which has no tags), so this
tool compares them with `packages/preview/<name>` there.

Packages imported by our own Typst files (frontend/src/template, marketing/flyer) are the roots. A newer
version of a root is downloaded (raster images are skipped), its `@preview/...` imports are downloaded
too, the imports in our files and the package list in the vendor README are rewritten and vendored
versions that nothing uses any more are removed. Dependencies are pinned by the package that imports them;
a newer version of such a dependency is only reported (it arrives with the next version of its parent).

    python3 backend/tools/update_typst_packages.py          # update the files in place
    python3 backend/tools/update_typst_packages.py --check  # only report, exit 1 when a root is outdated

Set GITHUB_TOKEN to avoid the unauthenticated API rate limit.
"""
import json
import os
import pathlib
import re
import shutil
import sys
import urllib.request

REPO = pathlib.Path(__file__).resolve().parents[2]
VENDOR = REPO / "backend/vendor/typst-packages/preview"
README = VENDOR.parent / "README.md"
ROOT_DIRS = [REPO / "frontend/src/template", REPO / "marketing/flyer"]
API = "https://api.github.com/repos/typst/packages/contents/packages/preview"
SKIP_EXT = {".png", ".jpg", ".jpeg", ".gif", ".webp"}
IMPORT = re.compile(r"@preview/([a-z0-9_-]+):(\d+\.\d+\.\d+)")
PACKAGE_LINE = re.compile(r"^Packages: .*$", re.M)


def parse_version(text):
    m = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", text)
    return tuple(int(g) for g in m.groups()) if m else None


def newest(versions):
    parsed = [v for v in versions if parse_version(v)]
    return max(parsed, key=parse_version) if parsed else None


def imports(text):
    return set(IMPORT.findall(text))


class Upstream:
    def _get(self, url):
        request = urllib.request.Request(url, headers={"User-Agent": "pdfcraft-update-typst-packages"})
        token = os.environ.get("GITHUB_TOKEN")
        if token and url.startswith("https://api.github.com/"):
            request.add_header("Authorization", f"Bearer {token}")
        with urllib.request.urlopen(request, timeout=60) as response:
            return response.read()

    def versions(self, name):
        return [e["name"] for e in json.loads(self._get(f"{API}/{name}")) if e["type"] == "dir"]

    def fetch(self, name, version, target):
        def walk(url, directory):
            for entry in json.loads(self._get(url)):
                path = directory / entry["name"]
                if entry["type"] == "dir":
                    walk(entry["url"], path)
                elif path.suffix.lower() not in SKIP_EXT:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(self._get(entry["download_url"]))

        walk(f"{API}/{name}/{version}", target)


def our_files(root_dirs):
    return sorted(p for d in root_dirs for p in d.rglob("*.typ"))


def vendored(vendor):
    return {(p.parent.name, p.name) for p in vendor.glob("*/*") if p.is_dir()}


def dependencies(vendor, name, version):
    found = set()
    for path in (vendor / name / version).rglob("*.typ"):
        found |= imports(path.read_text(encoding="utf-8"))
    found.discard((name, version))
    return found


def closure(vendor, roots):
    seen = set()
    todo = list(roots)
    while todo:
        package = todo.pop()
        if package in seen:
            continue
        seen.add(package)
        if (vendor / package[0] / package[1]).is_dir():
            todo.extend(dependencies(vendor, *package))
    return seen


def run(upstream, files, vendor, readme, update):
    """Returns (report lines, number of outdated roots)."""
    texts = {f: f.read_text(encoding="utf-8") for f in files}
    roots = set().union(*(imports(t) for t in texts.values())) if texts else set()
    report, outdated, bump = [], 0, {}
    latest_of = {}

    def latest(name):
        if name not in latest_of:
            latest_of[name] = newest(upstream.versions(name))
        return latest_of[name]

    for name, version in sorted(roots):
        latest_version = latest(name)
        if latest_version and parse_version(latest_version) > parse_version(version):
            outdated += 1
            bump[(name, version)] = latest_version
            report.append(f"{name}: {version} -> {latest_version}")
        else:
            report.append(f"{name}: {version} is current")

    targets = {(n, bump.get((n, v), v)) for n, v in roots}
    if update:
        todo = list(targets)
        while todo:
            name, version = todo.pop()
            directory = vendor / name / version
            if not directory.is_dir():
                upstream.fetch(name, version, directory)
                report.append(f"downloaded {name} {version}")
            todo.extend(d for d in dependencies(vendor, name, version) if not (vendor / d[0] / d[1]).is_dir())

    keep = closure(vendor, targets) if update else closure(vendor, roots)
    for name, version in sorted(keep - roots - targets):
        latest_version = latest(name)
        if latest_version and parse_version(latest_version) > parse_version(version):
            report.append(f"{name}: {version} (dependency, newest is {latest_version}; pinned by the package that imports it)")
        else:
            report.append(f"{name}: {version} (dependency) is current")

    if update:
        for name, version in sorted(vendored(vendor) - keep):
            shutil.rmtree(vendor / name / version)
            report.append(f"removed {name} {version}")
            if not any((vendor / name).iterdir()):
                (vendor / name).rmdir()
        for path, text in texts.items():
            new = text
            for (name, old), version in bump.items():
                new = new.replace(f"@preview/{name}:{old}", f"@preview/{name}:{version}")
            if new != text:
                path.write_text(new, encoding="utf-8")
        write_readme(readme, keep)
    return report, outdated


def write_readme(readme, keep):
    names = [f"{n} {v}" for n, v in sorted(keep)]
    text = readme.read_text(encoding="utf-8")
    line = f"Packages: {', '.join(names)} (all used for the EPC QR code)."
    new = PACKAGE_LINE.sub(lambda _: line, text, count=1)
    if new != text:
        readme.write_text(new, encoding="utf-8")


def main(argv):
    check = "--check" in argv
    report, outdated = run(Upstream(), our_files(ROOT_DIRS), VENDOR, README, update=not check)
    print("\n".join(report))
    if check and outdated:
        print(f"\n{outdated} vendored Typst package(s) outdated; run backend/tools/update_typst_packages.py")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
