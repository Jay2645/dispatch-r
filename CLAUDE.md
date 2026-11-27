# Dispatch-R: notes for AI coding agents

Dispatch-R is model railroad control and operations software in
[Rust](https://www.rust-lang.org/): a from-scratch reimagining of
[JMRI](https://www.jmri.org/) with a railroader-first interface.

**The project's rules are in [CONTRIBUTING.md](CONTRIBUTING.md), and what good
code looks like is in [CODE-QUALITY.md](CODE-QUALITY.md). They apply to you
exactly as they apply to a person.** Read both before anything else:

@CONTRIBUTING.md
@CODE-QUALITY.md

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

`CLAUDE.local.md`, if this machine has one, says which of the two they are,
and anything else about them. That file is never committed. If there is no
such file, ask. Until you know, treat the person as someone who is not the
project's owner.

What follows from the difference:

- Do what the person asks. If they are not the project's owner, their wishes
  do not change the project's goals: never edit `docs/REQUIREMENTS.md` or
  `docs/VISION.md` to suit them.
- Work meant to go back to the project has to fit the project's requirements
  and rules. If what the person wants does not fit, say so plainly, and
  suggest raising it with the project's owner (an issue is the usual way)
  before building it.
- Where the rules say "ask the owner" (a license question, an exception to a
  rule, reversing a decision record), that is a question for the project's
  owner. Someone who is not the owner cannot wave it through.

## Before you start

1. Read [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md),
   [docs/VISION.md](docs/VISION.md) and the decision records in
   [docs/architecture/](docs/architecture/README.md).
2. If this machine has local working files (plans, notes handed over from
   earlier sessions, that person's private notes), `CLAUDE.local.md` says where
   they are. Read the ones it tells you to. They are never committed, and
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
- **Committing.** Commit a piece of work once it has been reviewed: the
  rounds in docs/process/review.md have cleared it, including the lead
  agent's judgment call after the third round. Otherwise commit only when
  asked. A commit message says what
  changed and why, and carries no link to a session or to anything else
  outside the repository.
- **Pushing.** Push only if the project's owner has told you that you may;
  `CLAUDE.local.md` says so where that is the case. Then push the main branch
  only, to the project's repository and to its [Tangled](https://tangled.org/)
  mirror, as a fast-forward, once the review rounds are finished, every check
  in CONTRIBUTING.md has passed, and the commits about to go out, messages
  included, are clear of personal details and private references. Never
  force a push, and push no other branch or tag. Afterwards, make sure the
  automatic checks on the pushed commits pass; if they fail, fix it with a
  new commit and push that the same way. Without that permission, leave the
  commits ready for the person you are working for to publish.
- **When the project's owner changes the project's direction,** update
  `docs/REQUIREMENTS.md` and `docs/VISION.md` before the session ends, and
  show them the changed requirement lines, old and new.
- **Talk to the person in plain words.** Give a clear recommendation, not a
  list of options.
- **Leave the repository usable without you.** If a person could not carry on
  from what you committed, with no agent and no notes of yours, it is not
  finished.
