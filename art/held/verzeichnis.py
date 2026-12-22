"""Liste der Teile. Wer mit @baue markiert ist, gehört zum Helden"""

from .knochen import fest

TEILE = {}


def baue(f):
    TEILE[f.__name__] = f
    return f


KOPF = lambda P: fest(P, head=1.0)
