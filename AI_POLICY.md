# AI/LLM policy

Contributors may use LLMs for submissions in a responsible way. This file
defines what "responsible" means.

## LLMs are not people

Because LLMs/AI agents have personalities and often use words like "I"
(etc.), it can be easy to refer to e.g. Claude using a pronoun like "he".
This anthropomorphism can be dangerous, as it obscures the true nature of
AI systems and presents them as more than they are: a tool. 

LLMs are not necessarily a negative tool - they're fine - but they should be
referred to as a tool, e.g. "I used Claude to do XYZ", not "Claude and I...".

Thus, the project kindly asks that contributions please avoid
anthropomorphizing their LLM of choice when possible. When in doubt, replace
AI terms ("AI agent", "an LLM", "Claude", "ChatGPT", "Kimi") with "my jetski".

> "My jetski and I did a rad jump!"

vs.

> "I used my jetski to do a rad jump!"

and

> "I had my jetski go make some gnarly waves"

vs.

> "I rode my jetski and made some gnarly waves"

[Here is a great article on the subject and word choices to avoid.](https://buttondown.com/maiht3k/archive/how-to-talk-about-ai-without-adding-to-the/)
Note some suggestions go a bit far, but you will see language such as "LLM" used
instead of "AI" across the project (except in specific cases like the phrase "AI
slop"), and it is encouraged that contributors also adopt that language.

## Humans working with LLMs

Humans must know about every change that goes in, to a level of detail such that
they can be quizzed about it and answer the quiz questions accurately.

Giving an LLM a prompt and then handing back the result is not enough. You must
understand _why_ the LLM gave that result. You must also know _why_ the result
is correct, instead of some other result.

Simply "it gives the correct behavior and passes tests" is not good enough.
It may _seem_ to be good enough, but there are endless permutations of
possible answers which could do that same thing; how do you know that none of
the others is better?

[Here is an article talking about identifying AI slop in code](https://www.christianhaller.me/blog/projectblog/2026-05-17-AI_slop_eng/).
And then
[here is an article showing more common LLM anti-patterns](https://www.anaconda.com/blog/deslopping-ai-code).
No magic test will have the LLM fix its own work. I'm also not going to
claim that most LLM work is bad - clearly, it isn't. But it is important
when working that you understand what your LLM is doing, what outputs
its producing, and if those are _correct_ outputs, or _convenient_ outputs.

Yes, it takes more credits; the alternative is writing it yourself, I'm afraid.

## A person in the loop

The README does not allow anyone to commit work that is fully "vibe-coded". Here,
"fully vibe-coded" means that no person had any input at all on what was
committed. Fully vibe-coded work is not allowed.

A person is in the loop when they read over the work or its reviews and
react to them, correct it, or steer it. They do not have to give a final
approval before each piece of work is committed, but they must know what is
being committed.

Work that is never committed, such as a mockup or a local note, is not
covered by this rule.

## How LLM agents contribute

- An LLM agent's work reaches the main branch only through a pull request. A
  person reviews it, asks for changes, and merges it. An agent never pushes to
  the main branch on [GitHub](https://github.com/) and never merges a pull
  request, with one exception. If every commit in a pull request is from
  [Dependabot](https://docs.github.com/code-security/dependabot), an agent that
  works for the project's owner may merge it. After a merge, an agent copies
  GitHub's main branch, unchanged, to the [Tangled](https://tangled.org/)
  mirror.
- Pull requests may be stacked, or the work kept on a branch of its own.
- An agent works in a folder of its own, never in the working copy of the
  person it works for, so they can always carry on without the agent.
  The steps are in [AGENTS.md](AGENTS.md), along with the rest of the
  instructions for agents.
