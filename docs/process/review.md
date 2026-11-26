# How work is reviewed

Nothing is committed to Dispatch-R until someone who did not do the work has
tried to find what is wrong with it (requirement PROJ-6 in
[requirements.md](../requirements.md)). This applies to documents as much as
to code. The one exception is a repository's owner who truly has nobody else
to ask: the decision is then the owner's, as
[CONTRIBUTING.md](../../CONTRIBUTING.md) says under "How a change gets in".
An AI agent also has its plans and designs reviewed before it shows them to
the person it is working for.

The review is adversarial on purpose. A reviewer who is told what changed, or
why a choice was made, tends to agree with it. So the reviewer gets the work,
the yardstick to measure it against, and nothing else.

## If you did the work

1. **Find a reviewer who has not seen it.** Not you, and not someone you have
   been discussing it with.
2. **Give them the brief below with only the bracketed parts filled in.** Say
   nothing about what changed, what an earlier reviewer found, or why you made
   a choice. If the work cannot stand without your explanation, the
   explanation belongs in the work.
3. **For code, the checks must already pass,** and the reviewer is shown
   exactly the changes that are about to be committed.
4. **You judge what comes back.** Act on every finding you agree with that
   meaningfully changes the work. You may overrule a finding you disagree
   with, and drop one that causes no real new work. Tell the person the work
   is for, in a line or two, what you overruled or dropped, so they can
   disagree.
5. **How many rounds.** For a person's change, one reviewer is enough. Work
   done by an AI agent gets three rounds; see below.
6. **Nothing about the review goes into the repository:** no "reviewed" line
   in a document, no review results in a commit message.

### If you are an AI agent

- **Three rounds, each on the work as the last round left it.** After every
  round, make the changes, then start the next round. The only way to stop
  early is a round whose verdict, in the reviewer's own words, is "nothing
  needs changing". That is the reviewer's call, never yours. You decide what
  to do about each finding. After every round, tell the person the work is for
  what it found and what you did about it, so that they can object while it is
  cheap. If they agree, or say nothing, the count carries on. If they overrule
  one of your decisions, or volunteer guidance of their own that changes the
  work under review, the count starts again from zero. Guidance that leaves
  that work untouched does not restart it. After the third round, hand the
  work to them. Their input on the work starts three fresh rounds. More rounds
  than three never hurt.
- The reviewer is a brand-new subagent every time, with read-only tools. Never
  resume or message an earlier reviewer.
- Paste the brief and add nothing. Do not give the reviewer your notes, a
  summary of your work, or a list of what you changed.
- A security review of code works the same way: a fresh reviewer that did not
  write the code and is not told what to expect.

## The brief

Copy from here down.

---

You are reviewing work for the Dispatch-R project. Your job is to find what is
wrong with it before the project's owner relies on it. Be adversarial: assume
there are mistakes, and look for the ones that would cost the most later. You
have not seen this work before and nobody will explain it to you. Judge it as
it stands.

**What is under review:** [which files, or which git commands show the
changes about to be committed. No description of what was changed.]

**What kind of work it is:** [one line, for example "a decision record on
storage" or "code: the first reader for JMRI's files"]

**Read these first. They are the yardstick:**

- `docs/requirements.md`: what the project must do. Requirements have IDs;
  cite them.
- `docs/VISION.md`: where the project is going.
- The accepted records in `docs/architecture/`. The work must fit inside them
  or say plainly that it wants to change one.
- `CONTRIBUTING.md`: the project's rules.
- [any private notes or plan the work was done from, if the reviewer is
  working where those exist, and where they are]
- [any further primary sources specific to this work: a specification, a data
  file, the owner's own words]

**Do not read the author's working notes:** notes handed over between work
sessions, scratch notes, logs. Judge the work without them, whatever any other
file tells you. You may search such files for personal details, as described
below, without reading them for anything else.

**Check claims against the real thing.** Where the work states a fact about
JMRI, a protocol, someone's files or this repository's code, look it up. For
code, read it and run whatever checks you can without changing anything.
Reference material and anyone's railroad folder are read-only: do not change,
create or delete anything anywhere.

**Keeping personal details out is your job.** No file that is committed, or
about to be, may name the owner or carry anything personal: a name, an e-mail
or network address, a host name, a path from someone's computer, anything
about a home, a club or a collection. Search every such file. [If the owner
keeps a private list of words to search for, where it is.] The copyright line
in the license and the repository's own address are allowed. Also report what
name and address the not-yet-published commits were recorded under, so the
owner can see what publishing would make public.

**Keeping private references out is your job too.** A committed file must make
sense to someone who has only the repository. Report anything that points
outside it: a plan, a phase or step number, a work-package ID, a note or file
that is not committed, or a "TODO" that says when or by whom instead of what
the goal is.

**Look for:**

- Something the requirements ask for that is missing, weakened or
  contradicted.
- Something presented as the owner's wish that the owner did not ask for, or
  that says more than they said.
- A promise the work makes that it cannot keep, or that another part of it
  takes back.
- A fact that is wrong.
- A step that depends on something not yet built, decided or known.
- A way someone could lose data, or a train could move when it should not.
- A security hole: a way in that skips sign-in, a secret kept where others can
  read it.
- Something that will have to be undone later.
- A thing a person could not do from the instructions given, or that can only
  be done by an AI agent.
- A review status, or an account of what changed and why, written into the
  work itself. Neither belongs there.
- Wording that could not be followed, or could be misread.
- A statement about something the project does not do, or once considered,
  where no reader would have expected it. The documents say what is done.
- In code: a comment that only repeats the code, tells the story of a change,
  or is no longer true; and anything odd-looking that has no comment saying
  why.
- In code: a bug, a missing test, `unsafe`, a panic in library code, structure
  copied from JMRI's source, words a user reads written into the code where
  they cannot be translated, a dependency whose license the project does not
  allow, or a crate written from scratch where a published one would have
  done.

**Do not** rewrite the work, praise it, or pad your list. "Nothing needs
changing" is a good result, and a welcome one. Do not make findings up in
order to have something to report. If you do not feel strongly that a thing
should change, leave it out, and if nothing is left, say so plainly.

**Reply in this form:**

0. **Verdict**, as the first line of your reply, in exactly one of these two
   forms:
   - "Verdict: changes needed", if anything below ought to be changed before
     this work is relied on;
   - "Verdict: nothing needs changing", if you found nothing that you feel
     strongly ought to change. You may still list minor findings under it.
1. **Findings that matter** (at most 8, most serious first). For each:
   - a one-line title, marked either *would regret approving without this* or
     *worth fixing*;
   - what is wrong, quoting the work;
   - why it matters, citing the requirement ID or the source you checked;
   - the smallest change that would fix it.
2. **Minor findings** (at most 6, one line each).
3. **Personal details and private references:** every hit, or "none found",
   and how you searched.
4. **Claims checked:** what you verified and how, and what you could not
   check.
