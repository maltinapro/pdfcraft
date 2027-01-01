import base64
import copy
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import deps_policy as p


APP = "pdfcraft-test[bot]"
BOT = "dependabot[bot]"


def pr(author=BOT, branch="dependabot/cargo/backend/group", labels=()):
    return {
        "number": 7, "commits": 1, "user": {"login": author},
        "head": {"ref": branch, "sha": "head"},
        "labels": [{"name": label} for label in labels],
    }


def update(**kwargs):
    return {
        "dependencyName": "example", "prevVersion": "1.2.3",
        "newVersion": "1.2.4", "dependencyType": "direct:production",
        "updateType": "version-update:semver-patch", **kwargs,
    }


def file(path="frontend/src/example.ts", added=("+const x = 1;",), removed=(), **kwargs):
    return {
        "filename": path, "status": "modified",
        "additions": len(added), "deletions": len(removed),
        "patch": "@@ -1 +1 @@\n" + "\n".join((*removed, *added)), **kwargs,
    }


def commit(*files, author="copilot[bot]", verified=True, committer=None):
    return {
        "sha": "head", "parents": [{"sha": "base"}],
        "author": {"login": author}, "committer": {"login": committer or author},
        "commit": {"verification": {"verified": verified}},
        "files": list(files),
        "stats": {"total": sum(f["additions"] + f["deletions"] for f in files)},
    }


class ClassificationTests(unittest.TestCase):
    def classify(self, updates=None, group="", pull=None):
        return p.classify(pull or pr(), [update()] if updates is None else updates, group, APP)[0]

    def test_human_and_other_bots_are_none(self):
        for author in ("person", "another[bot]", "github-actions[bot]"):
            self.assertEqual(self.classify(pull=pr(author)), "none")

    def test_app_lockfile_branch_is_auto(self):
        self.assertEqual(self.classify([], pull=pr(APP, "chore/refresh-npm-lockfile")), "auto")

    def test_other_app_branches_are_manual_even_with_security_metadata(self):
        self.assertEqual(self.classify(group="backend-security", pull=pr(APP)), "manual")

    def test_empty_metadata_preserves_each_class_label(self):
        for kind in p.CLASSES:
            self.assertEqual(self.classify([], pull=pr(labels=[f"deps:{kind}"])), kind)

    def test_empty_metadata_without_label_is_manual(self):
        self.assertEqual(self.classify([]), "manual")

    def test_conflicting_labels_choose_manual(self):
        self.assertEqual(self.classify([], pull=pr(labels=["deps:auto", "deps:manual"])), "manual")

    def test_security_group_precedes_special_packages_and_major(self):
        self.assertEqual(self.classify([
            update(dependencyName="typst", updateType="version-update:semver-major"),
        ], "backend-security"), "security")

    def test_special_packages_are_manual(self):
        for name in ("typst", "typst-as-lib", "ghcr.io/techarohq/anubis"):
            with self.subTest(name=name):
                self.assertEqual(self.classify([update(dependencyName=name)]), "manual")

    def test_major_is_manual(self):
        self.assertEqual(self.classify([update(updateType="version-update:semver-major")]), "manual")
        self.assertEqual(self.classify([update(newVersion="2.0.0")]), "manual")

    def test_direct_zero_minor_is_manual(self):
        for kind in ("direct:production", "direct:development"):
            self.assertEqual(self.classify([
                update(dependencyName="lopdf", prevVersion="0.48", newVersion="0.49", dependencyType=kind),
            ]), "manual")

    def test_direct_zero_zero_patch_is_manual(self):
        self.assertEqual(self.classify([update(prevVersion="0.0.1", newVersion="0.0.2")]), "manual")

    def test_indirect_zero_minor_and_zero_zero_are_auto(self):
        for old, new in (("0.48", "0.49"), ("0.0.1", "0.0.2")):
            self.assertEqual(self.classify([
                update(prevVersion=old, newVersion=new, dependencyType="indirect"),
            ]), "auto")

    def test_non_numeric_missing_and_digest_versions_are_manual(self):
        for value in ("", "latest", "1.2.3-rc1", "sha256:abcd", None):
            for key in ("prevVersion", "newVersion"):
                self.assertEqual(self.classify([update(**{key: value})]), "manual")

    def test_unknown_directness_is_manual(self):
        self.assertEqual(self.classify([update(dependencyType="")]), "manual")

    def test_patch_minor_action_and_direct_zero_patch_are_auto(self):
        for old, new in (("1.2.3", "1.2.4"), ("1.2.3", "1.3.0"), ("v6", "v6"), ("0.48.1", "0.48.2")):
            self.assertEqual(self.classify([update(prevVersion=old, newVersion=new)]), "auto")

    def test_every_package_in_group_is_checked(self):
        self.assertEqual(self.classify([update(), update(dependencyName="typst-pdf")]), "manual")


class GateTests(unittest.TestCase):
    def decide(self, commits, labels=(), action="opened", pull=None):
        return p.decide(pull or pr(labels=labels), [update()], "", APP, commits, action)

    def test_none_always_succeeds(self):
        self.assertEqual(self.decide([commit(file(".github/workflows/ci.yml"))], pull=pr("human"))[1], "success")

    def test_own_bot_commits_exempt_from_limits(self):
        self.assertEqual(self.decide([commit(file(".github/workflows/ci.yml"), author=BOT, committer="web-flow")])[1], "success")

    def test_another_bot_is_not_the_prs_own_bot(self):
        self.assertEqual(self.decide([commit(file(".github/workflows/ci.yml"), author=APP)])[1], "failure")

    def test_unverified_bot_authorship_is_not_trusted(self):
        self.assertEqual(self.decide([commit(file(".github/x"), author=BOT, verified=False)])[1], "failure")

    def test_missing_author_and_verification_are_not_trusted(self):
        c = commit(file(".github/x"))
        c["author"] = None
        c["commit"] = {}
        self.assertEqual(self.decide([c])[1], "failure")

    def test_approval_allows_protected_repair(self):
        self.assertEqual(self.decide([commit(file(".github/x"))], ["deps:approved"])[1], "success")

    def test_synchronize_ignores_approval(self):
        self.assertEqual(self.decide([commit(file(".github/x"))], ["deps:approved"], "synchronize")[1], "failure")

    def test_small_repair_succeeds(self):
        self.assertEqual(self.decide([commit(file())])[1], "success")

    def test_exact_file_and_line_limits_are_allowed(self):
        files = [file(f"src/{i}.rs", added=("+x",) * 20) for i in range(10)]
        self.assertIsNone(p.repair_limit([commit(*files)]))

    def test_file_limit(self):
        self.assertIn("10-file", p.repair_limit([commit(*(file(f"src/{i}.rs") for i in range(11)))]))

    def test_line_limit_counts_additions_and_deletions_across_commits(self):
        self.assertIn("200-line", p.repair_limit([
            commit(file(added=("+x",) * 100)), commit(file(removed=("-x",) * 101, added=())),
        ]))

    def test_repeated_file_counts_once(self):
        self.assertIsNone(p.repair_limit([commit(file()) for _ in range(11)]))

    def test_lockfiles_and_generated_openapi_are_size_exempt(self):
        files = [file(path, added=("+x",) * 201) for path in (
            "backend/Cargo.lock", "frontend/package-lock.json",
            "frontend/packages/editor/package-lock.json", "docs/openapi.yaml",
        )]
        self.assertIsNone(p.repair_limit([commit(*files)]))

    def test_every_protected_path(self):
        paths = (
            ".github/x", ".github/workflows/ci.yml", "deploy/x", "Dockerfile",
            "frontend/Dockerfile", "docker-compose.yml", "backend/deny.toml",
            "backend/vendor/x", "frontend/src/template/x.typ", "frontend/.oxlintrc.json",
            "frontend/scripts/bundle-budget.mjs", "frontend/nginx.conf",
            "frontend/security-headers.conf", "frontend/index.html",
            "backend/src/mollie.rs", "backend/src/mollie/checkout.rs",
            "backend/src/store.rs", "backend/src/store/tests.rs",
            "backend/src/withdrawal.rs", "backend/src/receipt.rs", "backend/src/free.rs",
            "backend/src/service_tokens.rs", "backend/src/einvoice.rs",
            "backend/src/einvoice/tests.rs",
        )
        for path in paths:
            with self.subTest(path=path):
                self.assertIn("protected", p.repair_limit([commit(file(path))]))

    def test_unprotected_paths(self):
        for path in ("backend/src/einvoice_parse.rs", "frontend/src/example.ts", "frontend/api/index.html"):
            self.assertIsNone(p.repair_limit([commit(file(path))]))

    def test_rename_cannot_escape_protected_or_size_limits(self):
        self.assertIn("protected", p.repair_limit([commit(file(previous_filename=".github/x"))]))
        self.assertIn("200-line", p.repair_limit([
            commit(file("backend/Cargo.lock", added=("+x",) * 201, previous_filename="src/x.rs")),
        ]))

    def test_test_deletion_is_rejected(self):
        for marker in ("#[test]", "#[tokio::test]", "it('x', () => {})", 'test("x", () => {})'):
            self.assertIn("removes", p.repair_limit([commit(file(added=(), removed=("-" + marker,)))]))

    def test_test_replacement_and_additions_are_allowed(self):
        self.assertIsNone(p.repair_limit([commit(file(added=("+test('new')",), removed=("-it('old')",)))]))

    def test_each_suppression_is_rejected(self):
        for marker in (
            "#[ignore]", '#[ignore = "reason"]', "it.skip(", "test.only(",
            "#[allow(dead_code)]", "// oxlint-disable", "// @ts-ignore",
            "// @ts-expect-error", "test . skip (",
        ):
            with self.subTest(marker=marker):
                self.assertIn("suppression", p.repair_limit([commit(file(added=("+" + marker,)))]))

    def test_removing_suppressions_is_allowed(self):
        self.assertIsNone(p.repair_limit([commit(file(added=(), removed=("-// @ts-ignore",)))]))

    def test_missing_truncated_patch_and_incomplete_file_list_fail(self):
        for c in (
            commit(file(patch="")), commit(file(patch="@@\n+x\n+y")),
            {**commit(file()), "stats": {"total": 5}},
        ):
            self.assertIn("incomplete", p.repair_limit([c]))

    def test_new_npm_dependency_in_each_section_is_rejected(self):
        for section in ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies"):
            f = file("frontend/package.json", before="{}", after=json.dumps({section: {"new": "1"}}))
            self.assertIn("new dependency", p.repair_limit([commit(f)]))

    def test_new_cargo_dependency_in_each_section_is_rejected(self):
        for section in (
            "dependencies", "dev-dependencies", "build-dependencies",
            "workspace.dependencies", "target.'cfg(unix)'.dependencies",
        ):
            f = file("backend/Cargo.toml", before="", after=f'[{section}]\nnew = "1"')
            self.assertIn("new dependency", p.repair_limit([commit(f)]))

    def test_dependency_versions_can_change(self):
        for path, before, after in (
            ("frontend/package.json", '{"dependencies":{"old":"1"}}', '{"dependencies":{"old":"2"}}'),
            ("backend/Cargo.toml", '[dependencies]\nold = "1"', '[dependencies]\nold = "2"'),
        ):
            self.assertIsNone(p.repair_limit([commit(file(path, before=before, after=after))]))

    def test_cargo_alias_cannot_hide_new_package(self):
        self.assertIn("new dependency", p.repair_limit([commit(file(
            "backend/Cargo.toml", before='[dependencies]\nold = "1"',
            after='[dependencies.old]\npackage = "new"\nversion = "1"',
        ))]))


class AdapterTests(unittest.TestCase):
    def test_api_uses_argument_list_and_slurped_pagination(self):
        with patch.object(p.subprocess, "check_output", return_value="[]") as run:
            self.assertEqual(p.api("repos/o/r/commits/x", True), [])
            run.assert_called_once_with(
                ["gh", "api", "repos/o/r/commits/x", "--paginate", "--slurp"], text=True,
            )

    def test_manifest_reads_content_without_checkout(self):
        with patch.object(p, "api", return_value={
            "type": "file", "encoding": "base64",
            "content": base64.b64encode(b'{"dependencies":{}}').decode(),
        }) as api:
            self.assertEqual(p.manifest("o/r", "head", "frontend/package.json"), '{"dependencies":{}}')
            api.assert_called_once_with("repos/o/r/contents/frontend/package.json?ref=head")

    def test_paginated_commits_and_files(self):
        c = commit(file(), file("src/other.rs"))
        c["parents"] = [{"sha": "base"}]
        pages = [{**c, "files": c["files"][:1]}, {**c, "files": c["files"][1:]}]
        with patch.object(p, "api", side_effect=[[[{"sha": "head"}]], pages]) as api:
            result = p.load_commits("o/r", pr(), BOT)
        self.assertEqual(len(result[0]["files"]), 2)
        self.assertTrue(all(call.args[1] for call in api.call_args_list))

    def test_each_commit_is_fetched_including_bot_commits(self):
        pull = pr()
        pull["commits"] = 2
        with patch.object(p, "api", side_effect=[
            [[{"sha": "bot"}], [{"sha": "head"}]],
            [commit(author=BOT)], [commit(file())],
        ]) as api:
            self.assertEqual(len(p.load_commits("o/r", pull, BOT)), 2)
            self.assertEqual(api.call_count, 3)

    def test_manifest_before_and_after_are_loaded(self):
        with patch.object(p, "api", side_effect=[
            [[{"sha": "head"}]], [commit(file("frontend/package.json"))],
        ]), patch.object(p, "manifest", side_effect=["{}", "{}"]) as manifest:
            result = p.load_commits("o/r", pr(), BOT)
            self.assertEqual(result[0]["files"][0]["before"], "{}")
            self.assertEqual(manifest.call_args_list[0].args, ("o/r", "base", "frontend/package.json"))
            self.assertEqual(manifest.call_args_list[1].args, ("o/r", "head", "frontend/package.json"))

    def test_commit_count_and_head_must_match(self):
        for summaries in ([], [{"sha": "other"}], [{"sha": "one"}, {"sha": "head"}]):
            with patch.object(p, "api", return_value=[summaries]), self.assertRaises(ValueError):
                p.load_commits("o/r", pr(), BOT)

    def run_main(self, pull=None, updates=None, action="opened", error=None):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "output"
            env = {
                "REPO": "o/r", "PR": "7", "HEAD_SHA": "head", "APP_LOGIN": APP,
                "ACTION": action, "UPDATES": json.dumps([update()]) if updates is None else updates,
                "GITHUB_OUTPUT": str(output), "GROUP": "",
            }
            with patch.dict(os.environ, env), patch.object(p, "api", return_value=pull or pr(), side_effect=error), patch.object(
                p, "load_commits", return_value=[commit(file())],
            ) as load:
                p.main()
            return dict(line.split("=", 1) for line in output.read_text().splitlines()), load

    def test_cli_writes_expected_outputs(self):
        result, _ = self.run_main()
        self.assertEqual(result["class"], "auto")
        self.assertEqual(result["gate"], "success")
        self.assertTrue(result["reason"])

    def test_humans_do_not_need_commit_inspection(self):
        result, load = self.run_main(pull=pr("human"))
        self.assertEqual((result["class"], result["gate"]), ("none", "success"))
        load.assert_not_called()

    def test_approval_does_not_require_readable_diffs(self):
        result, load = self.run_main(pull=pr(labels=["deps:approved"]))
        self.assertEqual(result["gate"], "success")
        load.assert_not_called()

    def test_sync_approval_still_loads_commits(self):
        _, load = self.run_main(pull=pr(labels=["deps:approved"]), action="synchronize")
        load.assert_called_once()

    def test_malformed_metadata_and_api_failure_fail_closed(self):
        for updates in ("not json", "{}", '[{}]'):
            result, _ = self.run_main(updates=updates)
            self.assertEqual(result["gate"], "failure")
        result, _ = self.run_main(error=subprocess.CalledProcessError(1, ["gh"]))
        self.assertEqual(result["gate"], "failure")

    def test_stale_head_fails_closed(self):
        pull = copy.deepcopy(pr())
        pull["head"]["sha"] = "new-head"
        result, _ = self.run_main(pull=pull)
        self.assertEqual(result["gate"], "failure")

    def test_api_failure_after_classification_preserves_class(self):
        with patch.object(p, "load_commits", side_effect=ValueError("incomplete")):
            with tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / "output"
                with patch.dict(os.environ, {
                    "REPO": "o/r", "PR": "7", "HEAD_SHA": "head", "APP_LOGIN": APP,
                    "ACTION": "opened", "UPDATES": "[]", "GROUP": "",
                    "GITHUB_OUTPUT": str(output),
                }), patch.object(p, "api", return_value=pr(labels=["deps:security"])):
                    p.main()
                self.assertIn("class=security\ngate=failure\n", output.read_text())


class WorkflowTests(unittest.TestCase):
    workflow = Path(__file__).parents[1] / "workflows" / "deps-gate.yml"

    def run_step(self, name):
        lines = self.workflow.read_text().splitlines()
        start = lines.index(f"      - name: {name}")
        run = lines.index("        run: |", start)
        end = run + 1
        while end < len(lines) and (lines[end].startswith("          ") or not lines[end]):
            end += 1
        return "\n".join(line[10:] for line in lines[run + 1:end])

    def shell(self, name="Label and auto-merge", **env):
        # A shell function replaces gh; the production shell block cannot write to GitHub.
        mock = """
          gh() {
            if [ "$1" != api ]; then
              printf '%s\\n' "$*"
            elif [ "$4" = .head.sha ]; then
              printf '%s\\n' "$CURRENT_HEAD"
            else
              [ "$AUTO_MERGE" != error ] || return 1
              printf '%s\\n' "$AUTO_MERGE"
            fi
          }
        """
        return subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", mock + self.run_step(name)],
            text=True, capture_output=True,
            env={**os.environ, "PR": "7", "REPO": "o/r", "HEAD_SHA": "head",
                 "CURRENT_HEAD": "head", "CLASS": "auto", "GATE": "success",
                 "ENABLED": "off", "ACTION": "opened", "AUTO_MERGE": "true", **env},
        )

    def test_off_labels_but_disables_auto_merge(self):
        result = self.shell()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--add-label deps:auto", result.stdout)
        self.assertIn("--disable-auto", result.stdout)
        self.assertNotIn("--auto --squash", result.stdout)

    def test_on_arms_auto_and_security_with_head_guard(self):
        for kind in ("auto", "security"):
            result = self.shell(CLASS=kind, ENABLED="on")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("--auto --squash --match-head-commit head", result.stdout)
            self.assertIn(f"--add-label deps:{kind}", result.stdout)
            self.assertNotIn(f"--remove-label deps:{kind}", result.stdout)

    def test_manual_failure_or_unset_switch_disables_auto(self):
        for env in ({"CLASS": "manual"}, {"GATE": "failure"}, {"ENABLED": ""}):
            result = self.shell(**{"ENABLED": "on", **env})
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("--disable-auto", result.stdout)
            self.assertNotIn("--auto --squash", result.stdout)

    def test_changed_head_cannot_mutate_labels_or_merge(self):
        result = self.shell(CURRENT_HEAD="other")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")

    def test_off_without_armed_merge_is_a_noop(self):
        result = self.shell(AUTO_MERGE="false")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--add-label deps:auto", result.stdout)
        self.assertNotIn("pr merge", result.stdout)

    def test_disable_state_query_failure_is_not_ignored(self):
        self.assertNotEqual(self.shell(AUTO_MERGE="error").returncode, 0)

    def test_synchronize_removes_previous_approval(self):
        result = self.shell("Invalidate earlier approval", ACTION="synchronize")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--remove-label deps:approved", result.stdout)

    def test_only_base_is_checked_out_and_credentials_are_not_persisted(self):
        workflow = self.workflow.read_text()
        self.assertIn("pull_request_target:", workflow)
        self.assertEqual(workflow.count("uses: actions/checkout"), 1)
        self.assertIn("ref: ${{ github.event.pull_request.base.sha }}", workflow)
        self.assertNotIn("ref: ${{ github.event.pull_request.head", workflow)
        self.assertIn("persist-credentials: false", workflow)
        self.assertLess(workflow.index("Invalidate earlier approval"), workflow.index("uses: dependabot/fetch-metadata"))

    def test_ci_requires_automation_scripts(self):
        ci = (self.workflow.parent / "ci.yml").read_text()
        self.assertIn("  automation-scripts:", ci)
        needs = next(line for line in ci.splitlines() if line.strip().startswith("needs: [frontend"))
        self.assertIn("automation-scripts", needs)


if __name__ == "__main__":
    unittest.main()
