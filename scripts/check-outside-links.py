#!/usr/bin/env python3
"""Checks every link in our Markdown files, including the links to other sites.

The script runs lychee (https://lychee.cli.rs/), which follows the links. The script reports a link at
once if the page is gone. It does the same when a link points to a heading that the page does not have.
Sometimes a working site gives no answer. It may be busy, or it may block visitors from GitHub
(https://github.com/). When a link gives no answer, the script saves the link and the date in a file.
If the link still gives no answer after DAYS_WITHOUT_ANSWER days, the script reports the link. The
first argument is the command that runs lychee, and the second is the file with the dates:

    python3 scripts/check-outside-links.py lychee unanswered-links.json
    python3 scripts/check-outside-links.py lychee unanswered-links.json --dry-run

With --dry-run, the script does not write the file.

lychee has a setting that ignores timeouts. With that setting on, we would never hear about a site that
has shut down. lychee also has a cache, but it saves only the links that worked.

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import argparse
import datetime
import json
import subprocess
import sys
from pathlib import Path

# A site can be down for a week and come back.
DAYS_WITHOUT_ANSWER = 14
# 404 is Not Found, and 410 is Gone.
PAGE_IS_GONE = {404, 410}
# When a site does not answer, lychee's message starts with one of these texts. If the same
# link appears twice, lychee saves the first result. It can then report "Error (cached)" for the
# second copy.
NO_ANSWER = ("Network error", "Timeout", "Error (cached)")
# Exit status 2 means that lychee found a bad link. Statuses 1 and 3 mean that lychee itself failed.
LYCHEE_FOUND_FAILURES = 2


def failed_links(lychee):
    """Runs lychee on every Markdown file that git tracks. Returns the file and the details of each failed link."""
    listed = subprocess.run(["git", "ls-files", "-z", "--", "*.md"], capture_output=True, check=True, text=True).stdout
    files = [name for name in listed.split("\0") if name]
    run = subprocess.run(
        [lychee, "--no-progress", "--format", "json", *files], stdout=subprocess.PIPE, check=False, text=True
    )
    if run.returncode not in (0, LYCHEE_FOUND_FAILURES):
        sys.exit(f"check-outside-links: lychee failed with status {run.returncode}")

    report = json.loads(run.stdout)
    return [
        (file, link)
        for group in ("error_map", "timeout_map")
        for file, links in report[group].items()
        for link in links
    ]


def has_no_answer(status):
    """Returns true if the site gave no clear answer. The page could still exist."""
    if "code" in status:
        return status["code"] not in PAGE_IS_GONE
    return status["text"].startswith(NO_ANSWER)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("lychee", help="the command that runs lychee")
    parser.add_argument("record", type=Path, help="the file that stores when each link first failed")
    parser.add_argument("--dry-run", action="store_true", help="do not write the file")
    args = parser.parse_args()

    today = datetime.datetime.now(datetime.timezone.utc).date()
    before = json.loads(args.record.read_text(encoding="utf-8")) if args.record.exists() else {}
    unanswered = {}
    broken = 0

    for file, link in failed_links(args.lychee):
        url, status = link["url"], link["status"]
        place = f"{file}:{link['span']['line']}: {url}"
        if not has_no_answer(status):
            print(f"{place}: {status['text']}", file=sys.stderr)
            broken += 1
            continue

        unanswered[url] = before.get(url, today.isoformat())
        days = (today - datetime.date.fromisoformat(unanswered[url])).days
        if days >= DAYS_WITHOUT_ANSWER:
            print(f"{place}: no answer for {days} days. {status['text']}", file=sys.stderr)
            broken += 1

    if not args.dry_run:
        args.record.write_text(json.dumps(unanswered, indent=2) + "\n", encoding="utf-8")

    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
