# Dispatch-R: notes for LLM coding agents

Dispatch-R is model railroad control and operations software in
[Rust](https://www.rust-lang.org/): a from-scratch reimagining of
[JMRI](https://www.jmri.org/) with a railroader-first interface.

**The project's rules are in [CONTRIBUTING.md](CONTRIBUTING.md), and what good
code looks like is in [CODE_QUALITY.md](CODE_QUALITY.md). They apply to you
exactly as they apply to a person.** Read both before anything else, along with
the rules for using LLMs in [AI_POLICY.md](AI_POLICY.md).

This file adds only what is particular to working as an agent. A person never
needs it.

## The project, and the person you are working for

These are two different things. Keep them apart.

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
- Where the rules say "ask the owner" (a license question, an exception to a
  rule, reversing a decision record), that is a question for the project's
  owner. Someone who is not the owner cannot wave it through.

## Before you start

1. Read [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md),
   [docs/VISION.md](docs/VISION.md), and the decision records in
   [docs/architecture/](docs/architecture/README.md).
2. If this machine has local working files (plans, notes handed over from
   earlier sessions, that person's private notes), find them through the local
   notes file and read the ones it tells you to. They are never committed, and
   nothing you commit may mention them.
3. If you were started as a reviewer, follow the brief you were given and
   ignore steps 1 and 2.

## Rules for agents

- **Review.** A plan or a design goes through review before the person you are
  working for sees it. Any change goes through review before it is committed.
  For an agent, "a reviewer who has not seen the work" means a brand-new
  subagent each time, given the brief in
  [docs/process/review.md](docs/process/review.md) and nothing else. Count the
  rounds as that file says: three, restarting whenever the person you are
  working for overrules a decision of yours or volunteers guidance that
  changes the work under review.
- **Matching JMRI.** The two steps in CONTRIBUTING.md (write down what JMRI
  does, then write the code from that) are done by two different agents.
  Whatever you have read stays with you, so an agent that has opened JMRI's
  source for a part must not write that part. The agent that writes it is
  given the written description and nothing from JMRI's source.
- **Protected code.** Never edit a protected file (CONTRIBUTING.md, "Protected
  code") unless your task names it. When protected code is first added, add
  its paths as deny rules to `.claude/settings.json`.
- **Your own folder.** Work in a clone of your own, in a folder whose name
  says plainly that it is an agent's, never in the working copy of the person
  you are working for. Set the clone up as CONTRIBUTING.md says under
  "Getting set up", then install the git hooks with
  `pip install -r tools/requirements-dev.txt` and `pre-commit install` (what
  they run is in `docs/process/checks.md`), and bring the local notes file
  along, since a clone does not copy it. One of the
  hooks deletes old backups, copies of files git never tracked included. The review gate
  among those hooks switches itself on in
  [Claude Code](https://claude.com/product/claude-code), and records verdicts
  only from its reviewer subagents. In a project's cloud thread the reviewer
  files the verdict with a command, as the brief says. With another tool the gate stays off, as
  for a person; still do the review rounds, each with a fresh session given
  only the brief. Start your session
  in that folder, so that review records and hooks belong to it, and run
  your tools there too. Their copy stays
  as they left it, so they can always carry on without you.
- **Committing.** Commit on a branch of your own, never on the main branch,
  once the work has been reviewed: the rounds in docs/process/review.md have
  cleared it, including the lead agent's judgment call after the third
  round. Otherwise commit only when asked. A commit message says what
  changed and why, and carries no link to a session or to anything else
  outside the repository.
- **Pull requests.** Your work reaches the main branch only through a pull
  request, which a person reviews and merges. Push your own branch, and only
  once the review rounds are finished, every check in
  `docs/process/checks.md` has passed, and the commits about to go out,
  messages included, are clear of personal details and private references.
  Then open a pull request. Under "How you tried it" in its form, also give the
  evidence that a new test failed before the change, and add one line for each
  problem a check caught ("Caught by: check-comments"), so that catches can be
  counted.
  A change over the size limit in CONTRIBUTING.md is split, never waived:
  an agent does not skip `check-change-size` or add the "large change"
  label. Pull requests may be stacked, each on the branch of the one before. Never
  push to the main branch on [GitHub](https://github.com/), never merge a pull request, and never
  force a push. If the automatic checks fail on your pull request, fix it
  with a new commit on its branch. Push only to a repository whose owner has said you
  may; otherwise leave the branch ready for the person you are working for
  to publish.
- **The [Tangled](https://tangled.org/) mirror is yours to keep up,** when you work for the
  project's owner, in place of whoever merged. When GitHub's main branch is ahead of the
  mirror's, push it there: fetch it from GitHub first, then push it unchanged, as a fast-forward
  only. If the push is refused because the two have gone apart, stop and
  tell the person. The mirror's main branch is the only main branch you push to.
- **When the project's owner changes the project's direction,** update
  `docs/REQUIREMENTS.md` and `docs/VISION.md` before the session ends, and
  show them the old and new text of each changed requirement line.
- **Talk to the person in plain words.** Give a clear recommendation, not a
  list of options.
- **Leave the repository usable without you.** If a person could not carry on
  from what you committed, with no agent and no notes of yours, it is not
  finished.
