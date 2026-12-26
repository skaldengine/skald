import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "glass"))

STEPS = {
    "vessels": ("vessels", "every"),
    "stones": ("vessels", "stones"),
    "crystals": ("crystals", "every"),
    "discs": ("discs", "every"),
    "build": ("build", "every"),
    "house": ("house", "every"),
    "street": ("street", "every"),
    "sticker": ("sticker", "every"),
}

if __name__ == "__main__":
    from importlib import import_module

    for a in sys.argv[1:] or STEPS:
        m, f = STEPS[a]
        getattr(import_module(m), f)()
