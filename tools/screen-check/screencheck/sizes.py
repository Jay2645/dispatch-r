"""Window sizes: a size is "WIDTH" or "WIDTHxHEIGHT" in pixels."""

import re

# The last two are a phone held sideways.
DEFAULT_SIZES = "320,360,390,412,600,768,1024,1280,1920,844x390,915x412"
QUICK_SIZES = "412,1280"
HEIGHTS = {320: 700, 360: 760, 390: 844, 412: 870, 600: 900, 768: 1000, 1024: 768, 1280: 900, 1920: 1080}
PHONE_MAX = 699
PHONE_MAX_HEIGHT = 500


def dims(size):
    """'390' -> (390, 844); '844x390' -> (844, 390)."""
    if "x" in size:
        width, height = size.split("x")
        return int(width), int(height)
    return int(size), HEIGHTS.get(int(size), 800)


def sort_key(size):
    """Orders size labels by width, with labels such as 'all' first."""
    match = re.match(r"(\d+)(?:x(\d+))?", size)
    return (int(match.group(1)), int(match.group(2) or 0)) if match else (0, 0)


def is_phone(size):
    """True for a window as narrow as a phone, or as short as a phone held sideways."""
    width, height = dims(size)
    return width <= PHONE_MAX or height <= PHONE_MAX_HEIGHT
