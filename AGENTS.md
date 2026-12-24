# Dispatch-R: notes for LLM coding agents

Dispatch-R is model railroad control and operations software in
[Rust](https://www.rust-lang.org/): a from-scratch reimagining of
[JMRI](https://www.jmri.org/) with a railroader-first interface.

**The project's rules are in [CONTRIBUTING.md](CONTRIBUTING.md), and
[CODE_QUALITY.md](CODE_QUALITY.md) describes good code. They apply to you
exactly as they apply to a person.** Read both before anything else, along with
the rules for using LLMs in [AI_POLICY.md](AI_POLICY.md).

This file adds only what is particular to working as an agent. A person never
needs it.

## The project, and the person you are working for

Keep the project and the person apart:

- **The project** has its own goals. They are written down in
  [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) and
  [docs/VISION.md](docs/VISION.md), and they are decided by the project's
  owner: whoever maintains the repository that changes are finally meant for.
  "The owner" in the project's documents always means that person.
- **The person you are working for** is whoever started you. They may be the
  project's owner. They may equally be someone working in their own copy who
  means to send their work back to the project.

This machine may have a local notes file: `AGENTS.local.md`, or
`CLAUDE.local.md` for a tool that reads that name. Look there for which of the
two they are, and for anything else about them. That file is never committed. If
there is no local notes file, ask. Until you know, treat the person as someone
who is not the project's owner.

What follows from the difference:

- Do what the person asks. If they are not the project's owner, their wishes
  do not change the project's goals: never edit `docs/REQUIREMENTS.md`, the
  files under `docs/requirements/`, or `docs/VISION.md` to suit them.
- Work meant to go back to the project has to fit the project's requirements
  and rules. If what the person wants does not fit, say so plainly, and
  suggest raising it with the project's owner (an issue is the usual way)
  before building it.
- Take license questions to the project's owner, even when you are working for
  someone else. The owner also decides whether anyone may break a rule or
  reverse a decision record.

## Before you start

1. Read [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md),
   [docs/VISION.md](docs/VISION.md), and the decision records in
   [docs/architecture/](docs/architecture/README.md).
2. If this machine has local working files (plans, notes handed over from
   earlier sessions, that person's private notes), find them through the local
   notes file and read each file it names. They are never committed, and nothing
   you commit may mention them.
3. If you were started as a reviewer, follow the brief you were given and
   ignore steps 1 and 2.

## Rules for agents

- **Review.** A plan or a design goes through review before the person you are
  working for sees it. Any change goes through review before it is committed.
  For an agent, "a reviewer who has not seen the work" means a brand-new
  subagent each time, given the brief in
  [docs/process/review.md](docs/process/review.md) and nothing else.
  `scripts/write-review-brief.py` writes that brief and prints the message to
  send. Do three rounds, as that file explains. Start again at round one
  whenever the person you are working for overrules a decision of yours or volunteers guidance that
  changes the work under review.
- **Matching JMRI.** CONTRIBUTING.md splits the work into writing down what JMRI
  does, and then writing the code from that. A different agent does each step.
  Whatever you have read stays with you, so an agent that has opened JMRI's
  source for a part must not write that part. The agent that writes it is
  given the written description and nothing from JMRI's source.
- **Protected code.** Never edit a file that is listed in
  [docs/process/protected-files.txt](docs/process/protected-files.txt) unless
  your task names it. Do not change one with a cherry-pick or a revert either. A
  commit hook refuses a commit that touches one of those files. If your task
  names the file, run `SKIP=check-protected-files git commit`. If your task adds
  new protected code, add the new paths to `docs/process/protected-files.txt`
  and to the deny rules in `.claude/settings.json`. Commit those two files with
  `SKIP=check-protected-files git commit` too. If your tool refuses to edit
  them, ask the person you are working for to add the paths.
- **Your own folder.** Make your own clone. The name of the clone's folder has
  to show that an agent works there. Do all your work in your clone, and never
  touch the copy that belongs to the person who started you. Follow the steps
  under "Getting set up" in CONTRIBUTING.md. Then install the git hooks with
  `pip install -r tools/requirements-dev.txt` and `pre-commit install`. Run
  `git config dispatchr.agent true` in your clone too, whichever LLM tool you run
  on. That setting switches on the hooks that are only for agents.
  `docs/process/checks.md` lists the checks they run. Copy the local notes file
  into your clone, because git does not track that file. One of the hooks
  deletes old backups, even when they hold files that git never tracked. The
  review gate among those hooks switches itself on in [Claude
  Code](https://claude.com/product/claude-code), and records verdicts only from
  its reviewer subagents. If you work in a Claude project in the cloud, the
  reviewer has to record the verdict by running a command. The brief gives that
  command. With another tool the gate stays off, as for a person; still do the
  review rounds, each with a fresh session given only the brief. Start your
  session in that folder, so that review records and hooks belong to it, and run
  your tools there too. Their copy stays as they left it, so they can always
  carry on without you.
- **Committing.** Commit on a branch of your own, never on the main branch, once
  the work has been reviewed: the rounds in docs/process/review.md have cleared
  it, including the lead agent's judgment call after the third round. Otherwise
  commit only when asked. In the commit message, explain the change and the
  reason for it. Link only to things in the repository, and leave out the
  address of your agent session.
- **Pull requests.** Your work reaches the main branch only through a pull
  request, which a person reviews and merges. Push your own branch, and only
  once the review rounds are finished, every check in
  `docs/process/checks.md` has passed, and the commits about to go out,
  messages included, are clear of personal details and private references.
  Then open a pull request. Run each new test before you write the fix or the
  feature, and make sure that the test fails. Paste the output of the failed
  test under "How you tested" in the pull request form. If one of our checks
  found a problem, add a line that names the check. We count those lines to see
  which checks are useful. Put backticks around the whole line, like this:
  `Caught by: check-comments`.
  Before you open a pull request or edit its description, check the wording of
  the description. Save the description in a file outside the repository, then
  run `pre-commit run vale --files <the file>.md`. Fix each sentence the command
  refuses. If Claude Code wrote the description, a job on
  [GitHub](https://github.com/) repeats the check.
  A pull request over the size limit in CONTRIBUTING.md is split, never waived:
  an agent does not skip `check-change-size` or add the "large change" label.
  Pull requests may be stacked, each on the branch of the pull request before
  it. Never push to the main branch on GitHub, never merge a pull request, and
  never force a push. If the automatic checks fail on your pull request, fix it
  with a new commit on its branch. If auto-merge is on for the pull request,
  turn it off before you push. Then tell the person in a comment on the pull
  request. Push only to a repository whose owner has said you may; otherwise
  leave the branch ready for the person you are working for to publish.
- **The [Tangled](https://tangled.org/) mirror is yours to keep up,** when you work for the
  project's owner, in place of whoever merged. When GitHub's main branch is ahead of the
  mirror's, push it there: fetch it from GitHub first, then push it unchanged, as a fast-forward
  only. If the push is refused because the two have gone apart, stop and
  tell the person. The mirror's main branch is the only main branch you push to.
- **When the project's owner changes the project's direction,** update
  `docs/REQUIREMENTS.md` and `docs/VISION.md` before the session ends, and
  show them the old and new text of each changed requirement line.
- **Talk to the person in plain words.** Recommend one clear option
  instead of listing several.
- **Leave the repository usable without you.** If a person could not carry on
  from what you committed, with no agent and no notes of yours, it is not
  finished.
