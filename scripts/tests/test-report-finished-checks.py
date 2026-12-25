#!/usr/bin/env python3
"""Tests scripts/report-finished-checks.py.

The tests use a stand-in for gh (https://cli.github.com/).

The stand-in answers with made-up pull requests and workflow runs. The made-up
answers have the same fields as the real answers from GitHub
(https://github.com/). If a request has a wrong address or a wrong option, the
stand-in answers with an error. To see what each field means, read GitHub's
documentation of workflow runs
(https://docs.github.com/en/rest/actions/workflow-runs) and of pull requests
(https://docs.github.com/en/rest/pulls/pulls).

    python3 scripts/tests/test-report-finished-checks.py
"""

import datetime
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "report-finished-checks.py"
BY_AN_AGENT = "Fix the horn\n\nThe horn was silent.\n\nAssisted-by: LLM"
BY_A_PERSON = "Fix the horn\n\nThe horn was silent."
STILL_A_DRAFT = "Every check passed on commit abc, and this pull request is still a draft."
PULLS = "https://github.com/example/railroad/pull"
OUTAGES = (
    "gh: Bad Gateway (HTTP 502)",
    'Get "https://api.github.com/repos/": dial tcp: connection refused',
    "error connecting to api.github.com\ncheck your internet connection or https://githubstatus.com",
)
GH = """#!/usr/bin/env python3
import json, pathlib, sys
folder = pathlib.Path(__file__).parent
answers = json.loads((folder / "answers.json").read_text())
question = " ".join(sys.argv[1:]).removeprefix("api repos/{owner}/{repo}/")
address, _, comment = question.partition(" -f body=")
answer = answers.get(address, "gh: Not Found (HTTP 404)")
if isinstance(answer, str):
    sys.exit(answer)
if comment:
    with open(folder / "comments", "a") as file:
        file.write(comment)
else:
    # With --paginate and --jq, gh prints one item of the list on each line.
    for item in answer:
        print(json.dumps(item))
"""


def minutes_ago(minutes):
    time = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(minutes=minutes)
    return time.strftime("%Y-%m-%dT%H:%M:%SZ")


def run(conclusion, name="CI", number=1, minutes=60):
    """Makes the data for one run of a workflow.

    If the run has not ended, it has no conclusion.
    """
    status = "completed" if conclusion else "in_progress"
    data = {"id": number, "name": name, "workflow_id": name, "status": status, "conclusion": conclusion}
    return {**data, "updated_at": minutes_ago(minutes)}


def answers_for(runs, number=7, commit="abc", message=BY_AN_AGENT, comments=(), draft=True):
    """Makes the answers to every request about one pull request."""
    page = f"{PULLS}/{number}"
    pull = {"number": number, "title": "Fix the horn", "html_url": page, "draft": draft, "head": {"sha": commit}}
    every_item = "--paginate --jq .[]"
    return {
        f"pulls?state=open {every_item}": [pull],
        f"pulls/{number} --jq .mergeable": [True],
        f"actions/runs?event=pull_request&head_sha={commit} --paginate --jq .workflow_runs[]": runs,
        f"pulls/{number}/commits {every_item}": [{"commit": {"message": text}} for text in (message, BY_A_PERSON)],
        f"issues/{number}/comments {every_item}": [{"body": comment} for comment in comments],
        f"issues/{number}/comments": [],
    }


class FinishedChecks(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        gh = self.folder / "gh"
        gh.write_text(GH)
        gh.chmod(0o755)

    def run_script(self, answers, *options):
        (self.folder / "answers.json").write_text(json.dumps(answers))
        environment = {**os.environ, "PATH": f"{self.folder}{os.pathsep}{os.environ['PATH']}"}
        command = [sys.executable, str(SCRIPT), *options]
        return subprocess.run(command, env=environment, capture_output=True, text=True, check=False)

    def report(self, runs, *options, **about_the_pull_request):
        """Runs the script on one pull request. Returns the printed list."""
        result = self.run_script(answers_for(runs, **about_the_pull_request), *options)
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        return result.stdout

    def written_comments(self):
        file = self.folder / "comments"
        return file.read_text() if file.exists() else ""

    def test_a_draft_with_only_passed_and_skipped_checks_is_listed(self):
        printed = self.report([run("success"), run("skipped", "Links"), run("neutral", "Speed")])
        self.assertIn(f"{PULLS}/7: Fix the horn", printed)
        self.assertIn(STILL_A_DRAFT, printed)

    def test_a_pull_request_that_waits_for_nothing_is_not_listed(self):
        cases = {
            "ready for review": ([run("success")], False),
            "a check is still running": ([run("success"), run(None, "Links")], True),
            "no check has started": ([], True),
            "a maintainer has to approve the checks": ([run("success"), run("action_required", "Links")], True),
            "a check failed 29 minutes ago": ([run("failure", minutes=29)], True),
            "a check failed and then passed when it ran again": (
                [run("success", number=2), run("failure", number=1)],
                False,
            ),
        }
        for name, (runs, draft) in cases.items():
            with self.subTest(name):
                self.assertEqual(self.report(runs, draft=draft), "")

    def test_a_recent_failure_delays_an_older_one(self):
        runs = [run("failure", name="Old", minutes=90), run("failure", name="New", minutes=5)]
        self.assertEqual(self.report(runs, draft=False), "")

    def test_the_same_failures_in_a_different_order_repeat_no_comment(self):
        runs = [run("failure", name="First"), run("failure", name="Second")]
        self.report(runs, "--comment")
        first = self.written_comments()
        self.report(list(reversed(runs)), "--comment", comments=[first])
        self.assertEqual(self.written_comments(), first)

    def test_a_check_that_did_not_pass_is_listed(self):
        for conclusion in ("failure", "timed_out", "cancelled", "startup_failure"):
            for draft in (True, False):
                with self.subTest(conclusion=conclusion, draft=draft):
                    runs = [run(conclusion, minutes=31), run("success", "Size"), run(None, "Links")]
                    printed = self.report(runs, draft=draft)
                    self.assertIn(
                        f"These checks did not pass on commit abc: CI. For details, see {PULLS}/7/checks.", printed
                    )
                    self.assertNotIn(STILL_A_DRAFT, printed)

    def test_a_pull_request_with_a_conflict_is_listed(self):
        for runs in ([], [run("success")]):
            for draft in (True, False):
                with self.subTest(runs=runs, draft=draft):
                    answers = {**answers_for(runs, draft=draft), "pulls/7 --jq .mergeable": [False]}
                    printed = self.run_script(answers).stdout
                    self.assertIn("Commit abc conflicts with the base branch of this pull request.", printed)
                    self.assertNotIn(STILL_A_DRAFT, printed)

    def test_a_conflict_that_github_has_not_looked_for_yet_is_not_reported(self):
        answers = {**answers_for([run("success")], draft=False), "pulls/7 --jq .mergeable": [None]}
        result = self.run_script(answers)
        self.assertEqual((result.returncode, result.stdout), (0, ""))

    def test_a_comment_is_written_only_when_asked(self):
        self.report([run("success")])
        self.assertEqual(self.written_comments(), "")
        self.report([run("success")], "--comment")
        self.assertIn(STILL_A_DRAFT, self.written_comments())

    def test_a_person_gets_no_comment(self):
        self.assertIn(STILL_A_DRAFT, self.report([run("success")], "--comment", message=BY_A_PERSON))
        self.assertEqual(self.written_comments(), "")

    def test_the_same_comment_is_not_written_twice(self):
        for conclusion in ("success", "failure"):
            with self.subTest(conclusion):
                self.report([run(conclusion, minutes=90)], "--comment")
                first = self.written_comments()
                self.report([run(conclusion, number=2)], "--comment", comments=["Thanks!", first])
                self.assertEqual(self.written_comments(), first)
                (self.folder / "comments").unlink()

    def test_a_new_commit_gets_a_new_comment(self):
        for conclusion in ("success", "failure"):
            with self.subTest(conclusion):
                self.report([run(conclusion)], "--comment")
                first = self.written_comments()
                self.report([run(conclusion)], "--comment", commit="def", comments=[first])
                self.assertIn("commit def", self.written_comments())
                (self.folder / "comments").unlink()

    def test_a_refused_comment_does_not_stop_the_next_comment(self):
        horn, bell = answers_for([run("success")]), answers_for([run("success")], number=8, commit="def")
        pulls = next(iter(horn))
        answers = {**horn, **bell, pulls: horn[pulls] + bell[pulls], "issues/7/comments": "gh: Forbidden (HTTP 403)"}
        result = self.run_script(answers, "--comment")
        self.assertEqual(result.returncode, 1)
        self.assertIn("A request to GitHub failed. gh: Forbidden (HTTP 403)", result.stderr)
        self.assertIn("commit def", self.written_comments())

    def test_no_answer_from_github_is_reported_and_is_not_a_failure(self):
        for error in OUTAGES:
            for request in ("pulls?state=open --paginate --jq .[]", "issues/7/comments"):
                with self.subTest(error=error, request=request):
                    answers = {**answers_for([run("success")]), request: error}
                    result = self.run_script(answers, "--comment")
                    self.assertEqual(result.returncode, 0)
                    self.assertIn(f"GitHub did not answer. {error}", result.stderr)

    def test_any_other_error_is_a_failure(self):
        for error in ("gh: Not Found (HTTP 404)", "To get started with GitHub CLI, please run:  gh auth login"):
            with self.subTest(error):
                result = self.run_script({"pulls?state=open --paginate --jq .[]": error})
                self.assertEqual(result.returncode, 1)
                self.assertIn(error, result.stderr)


if __name__ == "__main__":
    unittest.main()
