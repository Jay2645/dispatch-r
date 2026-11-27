"""Words the screens must not use: a list in words.json plus what the glossary says is "never called".

The glossary is the table in section 7 of docs/design/ux-foundation.md. A row that says
"Never called a box number" adds the phrase "box number" (only phrases of two or more words:
a common single word is listed in words.json if it really is banned). Add other words to words.json.
"""

import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
CONFIG = HERE / "words.json"
GLOSSARY = HERE.parent.parent / "docs" / "design" / "ux-foundation.md"
NEVER_CALLED = re.compile(r"[Nn]ever called (?:an?|the )?([^,.;|]+?)(?=[,.;|]|$)")


def glossary_phrases(text):
    """The phrases the glossary says are never used, as {"phrase": ..., "use": ...}."""
    found = []
    for line in text.splitlines():
        if not line.startswith("|"):
            continue
        term = re.sub(r"[*`]", "", line.split("|")[1]).strip()
        found += [{"phrase": m.group(1).strip().lower(), "use": term.lower()} for m in NEVER_CALLED.finditer(line)]
    return found


def word_rules():
    """The rules to send to the page: {"phrases": [...], "regexes": [...]}."""
    config = json.loads(CONFIG.read_text(encoding="utf-8"))
    phrases = list(config["phrases"])
    if GLOSSARY.exists():
        known = {p["phrase"] for p in phrases}
        # A single word such as "track" is too common to ban everywhere; list it in words.json to ban it.
        phrases += [
            p
            for p in glossary_phrases(GLOSSARY.read_text(encoding="utf-8"))
            if p["phrase"] not in known and " " in p["phrase"]
        ]
    return {"phrases": phrases, "regexes": config["regexes"]}
