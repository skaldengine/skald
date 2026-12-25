import re
import sys

import lexers

ESCAPE = re.compile(r"\\(?:\r?\n\s*|x([0-9a-fA-F]{2})|u\{([0-9a-fA-F_]+)\}|(.))", re.S)
SIMPLE = {"n": "\n", "t": "\t", "r": "\r", "0": "\0"}
WORD = re.compile(r"[^\W_]+(?:_[^\W_]+)*|_+")
REMARK = re.compile(r"\s*--(?!\[)")


def value(token):
    m = re.match(r'(?:b|c)?(r?)(#*)"', token)
    body = token[len(m[0]) : len(token) - len(m[2]) - 1] if m else token
    if not m or m[1]:
        return body

    def one(e):
        if code := e[1] or e[2]:
            return chr(int(code.replace("_", ""), 16))
        return SIMPLE.get(e[3], e[3]) if e[3] else ""

    return ESCAPE.sub(one, body)


def lost(old, new):
    rows, i = new.split("\n"), 0
    for line in old.split("\n"):
        if i < len(rows) and WORD.sub("w", line) == WORD.sub("w", rows[i]):
            i += 1
        elif not REMARK.match(line):
            return line
    return "\n".join(rows[i:]) if i < len(rows) else None


def differs(name, old, new):
    if lexers.kind(name) not in lexers.LEXERS:
        return None
    a, b = ([(k, t[x:y], x) for k, x, y in lexers.tokens(name, t)] for t in (old, new))
    if [k for k, _, _ in a] != [k for k, _, _ in b]:
        return f"{name}: the kinds of its tokens are not the same any more"
    for (kind, was, at), (_, now, _) in zip(a, b):
        if was == now or kind in ("id", *lexers.COMMENTS):
            continue
        line = lost(value(was), value(now)) if kind == "str" and name.endswith(".rs") else None
        if kind != "str" or line is not None or (not name.endswith(".rs") and lost(was, now) is not None):
            return f"{name}:{old.count(chr(10), 0, at) + 1}: a text loses more than its remarks: {line or was!r}"
    return None


def test():
    import names

    drum = 'const D: &str = "-- Beats when somebody comes near\\nlocal Drum = {}\\n\\\nreturn Drum\\n";\n'
    cut = 'const D: &str = "return Drum\\n";\n'
    raw = 'const D: &str = r#"\n    -- Was hier steht\n    local tor = 1\n"#;\n'
    plain = 'const D: &str = r#"\n    local gate = 1\n"#;\n'
    where = "crates/skald-core/tests/case.rs"
    assert differs(where, drum, cut)
    assert names.rename(where, drum) == drum
    assert names.rename(where, raw) == plain
    assert differs(where, raw, plain) is None
    print("The proof sees a lost line, and the names lose none.")


if __name__ == "__main__":
    sys.exit(test())
