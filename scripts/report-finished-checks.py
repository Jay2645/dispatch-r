#!/usr/bin/env python3
"""Lists the open pull requests that are waiting for their authors.

The script lists a pull request in three cases:

- The pull request conflicts with its base branch.
- A check ended at least half an hour ago without passing.
- Every check passed, and the pull request is still a draft.

GitHub (https://github.com/) sends no notice of a conflict. GitHub also sends no
notice when the last check passes. The author may not look at the pull request
again for hours.

    python3 scripts/report-finished-checks.py
    python3 scripts/report-finished-checks.py --comment

With --comment, the script also writes a comment on a listed pull request if an
LLM agent worked on it. If the same comment is already there, the script does
not write it again. A workflow runs the script with --comment about every ten
minutes.

To run the script, install gh (https://cli.github.com/) and sign in to GitHub. A
GitHub outage should not make the workflow fail. If GitHub does not answer, the
script prints a message and exits with status 0.

We compared three similar tools:

- `gh pr list --draft --search "status:success"` lists finished drafts. We would
  still need a script that waits half an hour after a failed check and that
  writes each comment only once.
- Mark Ready When Ready (https://github.com/kenyonj/mark-ready-when-ready) marks
  a draft as ready for review if its checks pass. In this project the author
  does that. Only the author knows whether the work is finished.
- Label Merge Conflict (https://github.com/eps1lon/actions-label-merge-conflict)
  finds conflicts and can write a comment. It would also write on the pull
  requests of people.
"""

import argparse
import datetime
import json
import re
import subprocess
import sys

# If a workflow has nothing to do, GitHub skips the workflow. A skipped workflow
# does not stop a merge.
PASSED = {"success", "skipped", "neutral"}
# If a maintainer has to approve a run before it starts, the run has this
# conclusion. GitHub asks for approval when a person sends a first pull request
# from a fork.
WAITS_FOR_APPROVAL = "action_required"
# GitHub already sends an agent a notice when a check fails. The script waits
# this long to give the agent time to repair the problem.
TIME_FOR_A_REPAIR = datetime.timedelta(minutes=30)
# An LLM agent ends each commit message with this line. The text after the colon
# can be anything.
WRITTEN_BY_AN_AGENT = re.compile(r"^Assisted-by:", re.MULTILINE | re.IGNORECASE)
# gh prints one of these texts if GitHub or the network is down.
NO_ANSWER = re.compile(r'HTTP 5\d\d|^(Get|Post) "https|^error connecting to', re.MULTILINE)


def github(path, *options):
    """Sends a request to GitHub and returns the answer."""
    command = ["gh", "api", f"repos/{{owner}}/{{repo}}/{path}", *options]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout


def read_list(path, items=".[]"):
    """Reads a list from GitHub."""
    # The --paginate and --jq options make gh print one item of the list on each
    # line.
    lines = github(path, "--paginate", "--jq", items).splitlines()
    return [json.loads(line) for line in lines]


def newest_runs(commit):
    """Returns the newest run of each workflow on a commit.

    If someone edits the description of a pull request, some workflows run again
    on the same commit.
    """
    # GitHub also has a list of check runs. That list can be wrong in two ways.
    # If GitHub cannot start a workflow, the list leaves out every check of that
    # workflow. If a check does not have to pass, the list still shows its
    # failure.
    runs = read_list(f"actions/runs?event=pull_request&head_sha={commit}", ".workflow_runs[]")
    return {run["workflow_id"]: run for run in sorted(runs, key=lambda run: run["id"])}.values()


def has_ended(run):
    return run["status"] == "completed" and run["conclusion"] != WAITS_FOR_APPROVAL


def time_since(moment):
    # Python (https://www.python.org/) 3.10 cannot read a time that ends in "Z".
    then = datetime.datetime.fromisoformat(moment.replace("Z", "+00:00"))
    return datetime.datetime.now(datetime.timezone.utc) - then


def report_on(pull):
    """Returns the message for the author.

    If the author has nothing to do, returns `None`.
    """
    commit = pull["head"]["sha"]
    if github(f"pulls/{pull['number']}", "--jq", ".mergeable").strip() == "false":
        return (
            f"Commit {commit} conflicts with the base branch of this pull request. Until the conflict is "
            "resolved, GitHub does not check new commits."
        )

    runs = newest_runs(commit)
    failed = [run for run in runs if has_ended(run) and run["conclusion"] not in PASSED]
    if failed:
        if time_since(max(run["updated_at"] for run in failed)) < TIME_FOR_A_REPAIR:
            return None

        names = ", ".join(sorted(run["name"] for run in failed))
        return f"These checks did not pass on commit {commit}: {names}. For details, see {pull['html_url']}/checks."

    if not pull["draft"] or not runs or not all(has_ended(run) for run in runs):
        return None

    return (
        f"Every check passed on commit {commit}, and this pull request is still a draft. If the work is "
        "finished, mark the pull request as ready for review. If the work is not finished, write a comment "
        "that lists what is missing."
    )


def comment_on(pull, report):
    """Writes the report on the pull request.

    If no LLM agent worked on the pull request, or if the same report is already
    there, writes nothing.
    """
    number = pull["number"]
    commits = read_list(f"pulls/{number}/commits")
    if not any(WRITTEN_BY_AN_AGENT.search(commit["commit"]["message"]) for commit in commits):
        return

    if not any(report in comment["body"] for comment in read_list(f"issues/{number}/comments")):
        github(f"issues/{number}/comments", "-f", f"body={report}")


def exit_status(error):
    """Prints the reason for a failed request.

    Returns the exit status for the script.
    """
    is_outage = NO_ANSWER.search(error.stderr)
    problem = "GitHub did not answer" if is_outage else "A request to GitHub failed"
    print(f"report-finished-checks: {problem}. {error.stderr}", file=sys.stderr)
    return 0 if is_outage else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--comment", action="store_true", help="also comment on each listed pull request that an LLM agent worked on"
    )
    arguments = parser.parse_args()
    status = 0

    for pull in read_list("pulls?state=open"):
        try:
            report = report_on(pull)
            if report is None:
                continue

            print(f"{pull['html_url']}: {pull['title']}\n    {report}")
            if arguments.comment:
                comment_on(pull, report)
        except subprocess.CalledProcessError as error:
            status = max(status, exit_status(error))

    return status


if __name__ == "__main__":
    try:
        sys.exit(main())
    except subprocess.CalledProcessError as error:
        sys.exit(exit_status(error))
