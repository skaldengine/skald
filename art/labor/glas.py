"""Alles für die Laborszene „glas“. Teile in art/labor/glas/.
python art/labor/glas.py [gefaesse] [steine] [kristalle] [scheiben] [bau] [haus] [strasse] [aufkleber]
ohne Namen: alles"""

import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "glas"))

SCHRITTE = {
    "gefaesse": ("gefaesse", "alle"),
    "steine": ("gefaesse", "steine"),
    "kristalle": ("kristalle", "alle"),
    "scheiben": ("scheiben", "alle"),
    "bau": ("bau", "alle"),
    "haus": ("haus", "alle"),
    "strasse": ("strasse", "alle"),
    "aufkleber": ("aufkleber", "alle"),
}

if __name__ == "__main__":
    from importlib import import_module

    for a in sys.argv[1:] or SCHRITTE:
        m, f = SCHRITTE[a]
        getattr(import_module(m), f)()
