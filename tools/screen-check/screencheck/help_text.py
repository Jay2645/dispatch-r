"""[help-text]: checks the help text in the `data-help` of each control.

A person sees this text in the tour and in "What's this?". The rules are in
docs/design/ux-foundation.md, section 7, "Help text". A sentence such as 'The
signal shows "Stop"' passes for one reason only. The quoted word is the name of
an aspect in the rulebook. If a rule catches an entry, always reword the entry.

Similar tools: Vale (https://vale.sh/) checks the text of a page and skips the
`data-help` attributes. Once the help is in the translation files, consider
again whether to run a linter on those files.

To catch other wording, add a line to RULES.
"""

import re

# An entry that switches, opens, or shows help, a tour, a view, a look, the settings, or the rule book:
# the verb, then at most an article and one more word, then the thing itself, ending there.
SWITCHES_HELP = re.compile(
    r"^(?:Starts or stops|Shows or hides|Turns|Switches|Toggles|Starts|Opens|Shows|Hides|Displays)\s+"
    r"(?:on or off\s+|on\s+|off\s+|to\s+|between\s+)?(?:the\s+|a\s+|this\s+)?(?:[\w']+\s+)?"
    r"(?:help|tour|hints?|views?|screens?|menus?|looks?|themes?|settings|rule ?book|timetable|what(?:'|’)s this\??"
    r"|(?:help|hint|tour|realistic|friendly)\s+mode)"
    r"(?=\s+(?:on|off|of|for|at|to|in)\b|[.,!?]|$)",
    re.IGNORECASE,
)

# Verbs that make an object talk or think, after a word naming a thing on the screen or the layout.
# A signal showing a quoted aspect is allowed.
TALKING = re.compile(r"\b([\w-]+)(?: that| which)? (says|shows?|tells?|knows?|wants?|decides?)\b", re.IGNORECASE)
OBJECTS = {
    "form",
    "sheet",
    "screen",
    "page",
    "desk",
    "board",
    "panel",
    "banner",
    "card",
    "list",
    "signal",
    "lamp",
    "light",
    "clock",
    "switch",
    "key",
    "button",
}
# TALKING reads only the last word of the app's name, so this list has "kitten" for Rail Kitten.
OBJECTS |= {word + "s" for word in OBJECTS} | {"it", "this", "dispatch-r", "kitten"}
# In "The person at the board decides", a person comes first. The object is only where they are.
PERSON_AT = re.compile(
    r"\b(?:person|dispatcher|engineer|conductor|crew|yardmaster|operator|someone|whoever)\s+"
    r"(?:at|on|by|in|from|of|holds)(?: the| a| this)?\s*$",
    re.IGNORECASE,
)
SIGNAL_ASPECT = re.compile(r"\bsignal shows [\"“]", re.IGNORECASE)

# Bare verbs that make a short closing sentence an order to the reader.
COMMAND_VERBS = re.compile(r"^(?:Write|Use|Press|Tap|Check|Make|Remember)\b")
SHORT_COMMAND_WORDS = 8
LONGEST_SENTENCE_WORDS = 25
MOST_SENTENCES = 2

# [pattern, problem]. Each pattern is matched against the whole entry.
RULES = [
    (re.compile(r"^(?:This is|Here you can|Use this to|This screen)\b"), "points at the screen"),
    (re.compile(r"\b(?:lets you|allows you to|from here)\b", re.IGNORECASE), "points at the screen"),
    (re.compile(r"^(?:Says|Tells)\b"), "makes the control talk"),
    (re.compile(r"[–—]|\s-{1,2}\s|--"), "uses a dash"),
    (re.compile(r":\s+\w"), "lists items after a colon"),
    (re.compile(r"\b(?:then|after that)\b", re.IGNORECASE), "walks through steps"),
    (re.compile(r"^First\b|\b(?:first|next),", re.IGNORECASE), "walks through steps"),
    (re.compile(r"\byou (?:tap|press|click)\b", re.IGNORECASE), "walks through steps"),
    (re.compile(r", with\b"), "trails off into a picture"),
    (re.compile(r"\bso you (?:can|know)\b", re.IGNORECASE), "sells the feature"),
    (re.compile(r"\b(?:for when|when you want|if you(?:'|’)re not sure)\b", re.IGNORECASE), "describes the reader"),
    (re.compile(r", and it \w+s\b"), "trails off into a second clause"),
    (re.compile(r"\bwhere\b.*\band (?:who|what|which)\b", re.IGNORECASE), "pairs two abstract ideas"),
]


def sentences(text):
    """The entry's sentences, split after each full stop, question mark, or exclamation mark."""
    return [s for s in re.split(r"(?<=[.!?])\s+", text.strip()) if s]


def shape_problems(text):
    """Lists the problems with the entry's length, sentence count, and last sentence."""
    found = []
    parts = sentences(text)
    if len(parts) > MOST_SENTENCES:
        found.append(f"has {len(parts)} sentences; one is the aim, two at most")
    if any(len(s.split()) > LONGEST_SENTENCE_WORDS for s in parts):
        found.append(f"has a sentence over {LONGEST_SENTENCE_WORDS} words")
    last = parts[-1] if parts else ""
    if len(parts) > 1 and COMMAND_VERBS.match(last) and len(last.split()) <= SHORT_COMMAND_WORDS:
        found.append("ends on a short command")
    return found


def talking_problems(text):
    """A problem for each object the entry makes talk or think."""
    text = SIGNAL_ASPECT.sub("", text)
    return [
        f'makes an object talk or think ("{m.group(0)}")'
        for m in TALKING.finditer(text)
        if m.group(1).lower() in OBJECTS and not PERSON_AT.search(text[: m.start()])
    ]


def word_problems(text):
    """Lists the problems with the entry's wording."""
    found = [why for pattern, why in RULES if pattern.search(text)]
    if SWITCHES_HELP.match(text):
        found.append("switches, opens, or shows help, a mode, or a view instead of saying what it is")
    if not text.strip():
        found.append("is empty")
    return found + talking_problems(text)


def help_problems(entries):
    """[("help-text", text), ...] for each broken rule in [(control, help entry), ...]."""
    out = []
    for control, text in entries:
        for why in dict.fromkeys(word_problems(text) + shape_problems(text)):
            out.append(("help-text", f'{why}: {control} "{text[:60]}"'))
    return out
