"""The pages to check."""

import os
import re
from pathlib import Path
from typing import NamedTuple

from .output import complain
from .server import is_fragment
from .session import Target


class Pages(NamedTuple):
    """The pages given on the command line."""

    targets: list
    wrapped: set  # names of pages the tool wraps, because they are fragments
    files: dict  # name -> path, for pages that are files


def read_pages(args, server):
    """The pages to check, served by `server`. None if a file is missing, or a web address is given without
    --simulated: the tool clicks, toggles, and double-taps every control, which on a server connected to a
    command station would drive real trains."""
    targets, wrapped, files = [], set(), {}
    for arg in args.pages:
        if re.match(r"https?://", arg):
            if not args.simulated:
                complain(
                    f"{arg}: the tool presses every control on a page; give --simulated only for a server "
                    "that drives no real hardware"
                )
                return None
            targets.append(Target(arg, arg))
            continue
        path = Path(arg).resolve()
        if not path.is_file():
            complain(f"no such file: {arg}")
            return None
        name = os.path.basename(arg)
        targets.append(Target(name, server.add(path)))
        files[name] = path
        if is_fragment(path.read_text(encoding="utf-8")):
            wrapped.add(name)
    return Pages(targets, wrapped, files)
