from .bone import firm

PARTS = {}


def construct(f):
    PARTS[f.__name__] = f
    return f


HEAD = lambda P: firm(P, head=1.0)
