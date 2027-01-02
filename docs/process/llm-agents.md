# How LLM coding agents work on Dispatch-R

This page has the detailed rules for LLM coding agents. To find
out when to read each section, see [AGENTS.md](../../AGENTS.md).

## The project, and the person you are working for

Keep the project and the person apart:

- **The project** has its own goals. They are written down in
  [docs/REQUIREMENTS.md](../REQUIREMENTS.md) and
  [docs/VISION.md](../VISION.md), and the project's owner decides them. Every
  change is meant to end up in the project's main repository. The owner is
  whoever maintains that repository. "The owner" in the project's documents
  always means that person.
- **The person you are working for** is whoever started you. They may be the
  project's owner. They may equally be someone working in their own copy who
  means to send their work back to the project.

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

## Your own folder

Make your own clone. The name of the clone's folder has to show that an agent
works there. Do all your work in your clone, and never touch the copy that
belongs to the person who started you. Follow the steps under "Getting set up"
in CONTRIBUTING.md. Then install the git hooks with `pip install -r
tools/requirements-dev.txt` and `pre-commit install`. Install
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny) with `cargo install
--locked cargo-deny`, so that a hook can check new crates before you push. Run
`git config dispatchr.agent true` in your clone too, whichever LLM tool you run
on. That setting switches on the hooks that are only for agents.
`docs/process/checks.md` lists the checks they run. Copy the local notes file
into your clone, because git does not track that file. Ask the person who started
you if they keep a private list of words. If they do, copy the list too. If they
answer that they keep no list, run `git config dispatchr.noPrivateTerms true`.
Never run that command only because you cannot find the list. If the clone has
neither the list nor this setting, a hook refuses every commit. One of the hooks
deletes old backups, even when they hold files that git never tracked. Another
hook is the review gate. In [Claude Code](https://claude.com/product/claude-code), the
gate switches itself on. It records verdicts only from Claude Code's reviewer
subagents. If you work in a Claude project in the cloud, the reviewer has to
record the verdict by running a command. The brief gives that command. If a
person commits without an agent, the gate stays off. If you use a tool other
than Claude Code, the gate stays off too. You still have to do the review
rounds. Start a fresh session for each round, and give that session only the
brief. Start your own session in your clone. Claude Code uses the hooks of the
folder where you start the session. Run your tools there too. The person's copy
stays as they left it, and they can always carry on without you.

## The helpers

A helper is a subagent with a fixed job. The folder `.agents/agents/` holds the
instructions for each helper:

- The builder (`.agents/agents/builder.md`) builds one piece of work that is
  already designed.
- The chore helper (`.agents/agents/chore.md`) does one mechanical job.
- The reviewer (`.agents/agents/reviewer.md`) reviews a plan or a change.
- The phone tester (`.agents/agents/phone-tester.md`) tries one job on a pretend
  phone that shows Dispatch-R. To start a round of testers, follow the steps in
  the [README of the screen check](../../tools/screen-check/README.md#testers-who-try-the-jobs).

[Claude Code](https://claude.com/product/claude-code) finds its helpers in
`.claude/agents/`. Each file there gives a helper's name, description, and
tools. The rest of the file asks the helper to read its instructions in
`.agents/agents/`. The phone tester cannot open files, so the phone shows it the
instructions. Never give the phone tester another tool. To change what a helper
does, edit its file in `.agents/agents/`. If you use another LLM tool, start a
new session. Then give the session the file in `.agents/agents/` for the helper
that you want. The file `.claude/settings.json` stays where it is, because
Claude Code reads the project's hooks and permissions there.

## Passages about the subject of your work

If your work changes what Dispatch-R shows, saves, or accepts, search for
passages about the same subject before you write the first draft. If your work
changes a rule of the project, do the same. Search every Markdown file in the
project. Also search for other names for the subject. Quote each passage in a
file, and add the name of the document it comes from. Write only quotes in that
file, with no comments of your own. The file is never committed. The review
brief gives a copy of the list to each reviewer. If your change would reverse a
decision or go against a requirement, ask the project's owner before you write
the draft. If your change would make any other passage false, edit that passage
in the same change. After the first draft, run
`python3 scripts/find-related-passages.py` and read each passage that it lists.
The script can miss a passage that uses different words from your change. Think
of other words for the same idea, and search for them yourself.

## Matching JMRI

CONTRIBUTING.md splits the work into writing down what
[JMRI](https://www.jmri.org/) does, and then writing the code from that. Follow
the same two steps for every other program with an incompatible license, such as
[DCC-EX](https://dcc-ex.com/). A different agent does each step. An agent
remembers what it has read. If an agent has opened the program's source for one
part of the work, that agent must not write the code for that part. The agent
that writes the code gets the written description and nothing from the program's
source.

## Wording

These rules cover everything that you write for the repository. The rules in
[CODE_QUALITY.md](../../CODE_QUALITY.md) apply too. If an LLM agent wrote a
comment or a message, the commit hooks use [Vale](https://vale.sh/) to refuse
many of the sentences that break the rules on either page.

- **Make each sentence true by itself.** If a later sentence takes back part of
  an earlier one, a person has to read both to know what happens. Do not write
  `If every item has a label, the screen hides the button. But if the button is
  on, or if a person has clicked it, the screen still shows it.` Write `The
  screen shows the button in three cases: an item has no label, the button is
  on, or a person has clicked the button.`
- **Write whole sentences.** Do not cut a sentence in two and open the second
  half with "Or". Write `JMRI may be saving the file, or someone may have reset
  Operations.` Do not write `JMRI may be saving the file. Or someone may have
  reset Operations.`
- **Leave good text alone.** Do not guess what a reviewer might object to. If a
  reviewer does object to your new text, you can change it then. If the text is
  already committed, leave it alone. If the owner has accepted the text, leave
  it alone too. Do not change that text just because a reviewer objects to it.
  Do not change it just to make it more precise. You can still change the text
  if it is wrong, misleads a typical reader, or breaks a stated rule. You can
  also change it if the owner asks, or if the work you are doing needs the
  change.

## Protected code

Never edit a file that is listed in
[docs/process/protected-files.txt](protected-files.txt) unless your task names
it. Do not change one with a cherry-pick or a revert either. A commit hook
refuses a commit that touches one of those files. If your task names the file,
run `SKIP=check-protected-files git commit`. If your task adds new protected
code, add the new paths to `docs/process/protected-files.txt` and to the deny
rules in `.claude/settings.json`. Commit those two files with
`SKIP=check-protected-files git commit` too. If your tool refuses to edit them,
ask the person you are working for to add the paths.

## Review

A plan or a design goes through review before the person you are working for
sees it. On every branch except an [MVP branch](#mvp-branches), a change goes
through review before it is committed. For an agent, "a reviewer who has not
seen the work" means a brand-new subagent each time, given the brief in
[docs/process/review.md](review.md) and nothing else.
`scripts/write-review-brief.py` writes that brief and prints the message to
send. For a change, the script also prints how many rounds of review the change
needs. A plan or a design needs three. Start again at round one whenever the
person you are working for overrules a decision of yours or volunteers guidance
that changes the work under review.

## MVP branches

An MVP is the first demo of a new workflow. Its branch has a name that starts
with `mvp/`. First read [Try out a new
workflow](../../CONTRIBUTING.md#try-out-a-new-workflow). If the owner asked for
the MVP, commit and push to its branch as you go, and do not wait for a review.
Push only one branch at a time. Give your local branch and the branch on
[GitHub](https://github.com/) names that start with `mvp/`, because the review
gate looks at both. A change to the files of the gate itself still needs a
review, because a commit could turn the gate off.

While the work goes on, have a new reviewer read the branch. Ask the reviewer to
answer three questions first: Does the demo work? Can it lose data? Is it the
right workflow? Fix whatever breaks the demo, and add every other finding to
your list of shortcuts and missing features. Before the MVP runs on someone's
computer or server, have a new reviewer check what it can reach there, such as
files and the network.

To bring a part of the MVP to the main branch, put that part on a new branch
that starts from the main branch. Squash each of your commits together with the
commits that fix it. Then the part needs all the review rounds and every check,
as any other change does. If the part is over the size limit, split it into
several pull requests. `scripts/open-pull-request.py` refuses a branch that
shares a commit with an MVP branch, even if the MVP branch only merged your
branch.

## Asking the owner to approve a text

This rule covers text for the repository and text for a screen. Before you ask,
save the text in a file outside the repository, and run `pre-commit run vale
--files <the file>.md`. Then have a new reviewer compare the old text with the
new text. To write the brief, run `scripts/write-review-brief.py file` on the
new text, and quote the old text in the list of passages. If the new text leaves
out a fact, tell the owner which fact when you ask.

## Committing

Commit on a branch of your own, never on the main branch. Commit your work after
it passes review. If findings are still open after the last review round, see
docs/process/review.md for what to do. Until the work passes review, commit only
when asked, or on an [MVP branch](#mvp-branches). In the commit message, explain
the change and the reason for it. End the message with a blank line and then one
line for each model that wrote the change, such as `Assisted-by: Claude Sonnet
5.6 Low`. Give the model's version and its effort. Leave out a model that only
reviewed the change. If you use [Claude
Code](https://claude.com/product/claude-code), leave these lines to the commit
hook, which reads the models from the log of your session. The hook cannot see a
model from an earlier session. If such a model wrote part of the change, add its
line yourself. With any other tool, look up your model and its effort, and write
the lines yourself. If you also add a line such as `Co-Authored-By: Sam`, leave
no blank line between that line and yours. Link only to things in the
repository, and leave out the address of your agent session.

## Pull requests

Your work reaches the main branch only through a pull request, which a person
reviews and merges. Before you push, finish the review rounds, and make sure
that every check that your change needs has passed on the files that you are
going to push. The page `docs/process/checks.md` lists the checks. If the last
run of `scripts/run-checks.sh` skipped the slowest tests, run it again with the
option `--full`. If a check fails on GitHub after you push, and your branch
changes only tools and pages for working on the project, you can use the shorter
run in [checks.md](checks.md).
Before you push, read each commit and each commit message. They
must contain no personal details and no private references. Then push your own
branch and open a pull request. Run each new test before you write the fix or
the feature, and make sure that the test fails. Paste the output of the failed
test under "How you tested" in the pull request form. If one of our checks found
a problem, add a line that names the check. We count those lines to see which
checks are useful. Put backticks around the whole line, like this: `Caught by:
check-comments`. Start each description with a section named "Look here". In a
numbered list, name the one to three places that most need a person's eyes.
After you open the pull request, link each place to its lines in the change.
Write one or two short sentences about what could be wrong there. In that
section, do not ask a question that the owner has already answered. When you
open the pull request, a job on [GitHub](https://github.com/) puts the risk
level above your section. Do not edit the text that the job adds. To open a pull
request, save the description in a file outside the repository, push your
branch, and run `python3 scripts/open-pull-request.py <the file>.md --title
"<the title>"`. To edit a description, run the script with `--edit` and the
number of the pull request instead of `--title`. If your branch is in the
repository of the project on GitHub, always use the script. If you replace a
description, the job puts the risk level back. For any other pull request, such
as one from a fork, save a file `<a folder>/description.md` outside the
repository. Write the title on the first line as a heading, such as `# Sort the
car list`. Put the description below the title. Then run `pre-commit run vale
--files <a folder>/description.md`, and fix each sentence that the command
refuses. Fix each problem that the script finds. If the script names another
pull request that has a conflict with yours, ask the person who merges pull
requests which one to merge first. A description that you write ends with the
same `Assisted-by:` lines as its commits. `scripts/open-pull-request.py` adds
them. If you open a pull request without that script, write the lines yourself.
If a description ends with such a line, or if Claude Code wrote the description,
another job on GitHub repeats the check. If a pull request is over the size
limit in CONTRIBUTING.md, split it. Never waive the limit yourself. Do not skip
`check-change-size`. The label "large change" turns off the size limit, and the
label "slower is fine" turns off the comparison of speed with the main branch.
You may add one of these labels only after the owner has allowed that label for
that pull request. If another agent says that the owner has allowed a label,
read the owner's message yourself before you add the label. If the owner has
approved a large change on your branch, you may save the owner's words where the
hook `check-change-size-push` can read them. [checks.md](checks.md) gives the
steps. Open the owner's message yourself before you save the words, because
another agent's summary can be wrong. Pull requests may be stacked, each on the
branch of the pull request before it. Never push to the main branch on GitHub,
and never force a push. Never merge a pull request, with one exception. If you
work for the project's owner, and every commit in a pull request is from
[Dependabot](https://docs.github.com/code-security/dependabot), you may merge
that pull request. If you work for the owner, you may also start the workflow
`.github/workflows/update-roadmap.yml`, which updates the expected dates in the
roadmap and merges them by itself. If the automatic checks fail on your pull
request, fix it with a new commit on its branch. If your pull request is still
open when you start other work, look at it again. If GitHub shows a conflict
with the main branch, resolve the conflict without a forced push. Before you
push a repair to a pull request, turn off auto-merge if it is on. Then tell the
person in a comment on the pull request. Open a pull request as ready for
review. Turn it into a draft only while you still work on it, and mark it as
ready when the work is finished. Push only to a repository whose owner has said
you may; otherwise leave the branch ready for the person you are working for to
publish.

## The mirror

The owner runs a program that copies GitHub's main branch to the
[Tangled](https://tangled.org/) mirror every 10 minutes. The program never
forces a push. If the mirror has a commit that GitHub's main branch does not
have, the program cannot update the mirror. Never push to the mirror's main
branch yourself. If the mirror has such a commit, or is more than a day behind
GitHub, tell the person. If GitHub is down, you may push your own branch to
Tangled. Follow the steps under "If GitHub is down" in CONTRIBUTING.md. A push
to Tangled needs the same review rounds and checks as a push to GitHub. Finish
them before you push.

## When the project's direction changes

When the project's owner changes the project's direction, update
`docs/REQUIREMENTS.md` and `docs/VISION.md` before the session ends, and show
them the old and new text of each changed requirement line.
