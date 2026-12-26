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
  [docs/VISION.md](docs/VISION.md), and the project's owner decides them. Every
  change is meant to end up in the project's main repository. The owner is
  whoever maintains that repository. "The owner" in the project's documents
  always means that person.
- **The person you are working for** is whoever started you. They may be the
  project's owner. They may equally be someone working in their own copy who
  means to send their work back to the project.

This machine may have a local notes file: `AGENTS.local.md`, or
`CLAUDE.local.md` for a tool that reads that name. Look in that file to find
out whether the person is the project's owner and what else you should know
about them. The file is never committed. If there is no local notes file, ask.
Until you know, treat the person as someone who is not the project's owner.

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
  An agent remembers what it has read. If an agent has opened JMRI's source for
  one part of the work, that agent must not write the code for that part. The
  agent that writes the code gets the written description and nothing from
  JMRI's source.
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
  `pip install -r tools/requirements-dev.txt` and `pre-commit install`. Install
  [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) with
  `cargo install --locked cargo-deny`, so that a hook can check new crates
  before you push. Run
  `git config dispatchr.agent true` in your clone too, whichever LLM tool you run
  on. That setting switches on the hooks that are only for agents.
  `docs/process/checks.md` lists the checks they run. Copy the local notes file
  into your clone, because git does not track that file. One of the hooks
  deletes old backups, even when they hold files that git never tracked. Another
  hook is the review gate. In [Claude
  Code](https://claude.com/product/claude-code), the gate switches itself on. It
  records verdicts only from Claude Code's reviewer subagents. If you work in a
  Claude project in the cloud, the reviewer has to record the verdict by running
  a command. The brief gives that command. If a person commits without an agent,
  the gate stays off. If you use a tool other than Claude Code, the gate stays
  off too. You still have to do the review rounds. Start a fresh session for
  each round, and give that session only the brief. Start your own session in
  your clone. Claude Code uses the hooks of the folder where you start the
  session. Run your tools there too. The person's copy stays as they left it,
  and they can always carry on without you.
- **Committing.** Commit on a branch of your own, never on the main branch.
  Commit your work after it passes review. If findings are still open after the
  third review round, see docs/process/review.md for what to do. Until the work
  passes review, commit only when asked. In the commit message, explain the
  change and the reason for it. End each commit message with the line
  `Assisted-by: LLM`. Link only to things in the repository, and leave out the
  address of your agent session.
- **Pull requests.** Your work reaches the main branch only through a pull
  request, which a person reviews and merges. Before you push, finish the review
  rounds, and make sure that every check in `docs/process/checks.md` has passed.
  Before you push, read each commit and each commit message. They must contain
  no personal details and no private references. Then push your own branch and
  open a pull request. Run each new test before you write the fix or the
  feature, and make sure that the test fails. Paste the output of the failed
  test under "How you tested" in the pull request form. If one of our checks
  found a problem, add a line that names the check. We count those lines to see
  which checks are useful. Put backticks around the whole line, like this:
  `Caught by: check-comments`. Before you open a pull request or edit its
  description, check the wording of the description. Save the description in a
  file outside the repository, then run `pre-commit run vale --files <the
  file>.md`. Fix each sentence the command refuses. End a description that you
  write with a blank line and then the line `Assisted-by: LLM`. If a description
  ends with that line, or if Claude Code wrote the description, a job on
  [GitHub](https://github.com/) repeats the check. If a pull request is over the
  size limit in CONTRIBUTING.md, split it. Never waive the limit yourself. Do
  not skip `check-change-size`, and do not add the "large change" label. Pull
  requests may be stacked, each on the branch of the pull request before it.
  Never push to the main branch on GitHub, and never force a push. Never merge a
  pull request, with one exception. If you work for the project's owner, and
  every commit in a pull request is from
  [Dependabot](https://docs.github.com/code-security/dependabot), you may merge
  that pull request. If the automatic checks fail on your pull request, fix it
  with a new commit on its branch. If auto-merge is on for the pull request,
  turn it off before you push. Then tell the person in a comment on the pull
  request. Push only to a repository whose owner has said you may; otherwise
  leave the branch ready for the person you are working for to publish.
- **If you work for the project's owner, keep the
  [Tangled](https://tangled.org/) mirror up to date.** When no agent is at work,
  the person who merges a pull request updates the mirror. When you are at work,
  you update the mirror. If GitHub's main branch is ahead of the mirror's, fetch
  it from GitHub and push it to the mirror unchanged. Push it as a fast-forward
  only. If the mirror has a commit that GitHub's main branch does not have, the
  push is refused. In that case, stop and tell the person. The mirror's main
  branch is the only main branch you push to.
  If GitHub is down, you may push your own branch to Tangled. Follow the steps
  under "If GitHub is down" in CONTRIBUTING.md. A push to Tangled needs the same
  review rounds and checks as a push to GitHub. Finish them before you push.
- **When the project's owner changes the project's direction,** update
  `docs/REQUIREMENTS.md` and `docs/VISION.md` before the session ends, and
  show them the old and new text of each changed requirement line.
- **Talk to the person in plain words.** Recommend one clear option
  instead of listing several.
- **Leave the repository usable without you.** A person must be able to carry on
  from your commits without using an agent or reading your notes. Until they
  can, your work is not finished.
