import re

import lexers

CLAP = {"Args", "Parser", "Subcommand", "ValueEnum"}
OPEN, CLOSE = {"{", "(", "["}, {"}", ")", "]"}


def solid(text):
    return [(k, a, b, text[a:b]) for k, a, b in lexers.rust(text) if k not in ("ws", "comment")]


def match(tokens, i):
    depth = 0
    while True:
        depth += (tokens[i][3] in OPEN) - (tokens[i][3] in CLOSE)
        i += 1
        if depth == 0:
            return i


def real(tokens, i, end):
    words = [t[3] for t in tokens[i:end]]
    if words[2] != "cfg_attr":
        return words, tokens[i][1], tokens[end - 2][1]
    at = 4
    while words[at] != ",":
        at = match(tokens, i + at) - i if words[at] in OPEN else at + 1
    return words[:2] + words[at + 1 : -2] + ["]"], tokens[i][1], tokens[end - 3][1]


def head(tokens, i):
    docs, attrs = [], []
    while i < len(tokens):
        if tokens[i][0] == "doc":
            docs.append(tokens[i])
            i += 1
        elif tokens[i][3] == "#" and tokens[i + 1][3] == "[":
            end = match(tokens, i + 1)
            attrs.append(real(tokens, i, end))
            i = end
        else:
            break
    return docs, attrs, i


def said(docs):
    rows = []
    for _, _, _, s in docs:
        rows += s[3:].split("\n") if s.startswith("///") else s[3:-2].split("\n")
    rows = [r.strip() for r in rows]
    while rows and not rows[0]:
        rows.pop(0)
    while rows and not rows[-1]:
        rows.pop()
    parts = [" ".join(p.split("\n")) for p in re.split(r"\n{2,}", "\n".join(rows))]
    first = parts[0]
    short = first[:-1] if first.endswith(".") and not first.endswith("..") else first
    return short, "\n\n".join(parts) if len(parts) > 1 else None


def quote(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def attribute(role, docs, attrs):
    name, short, long = {
        "command": ("command", "about", "long_about"),
        "arg": ("arg", "help", "long_help"),
        "value": ("value", "help", None),
    }[role]
    a, b = said(docs)
    more = f", {long} = {quote(b)}" if b and long else ""
    own = f"{short} = {quote(a)}{more}"
    for words, start, close in attrs:
        if words[2] == name:
            if {short, long} & set(words):
                raise ValueError(f"{words} says {short} beside a doc comment")
            return close, ("" if words[-3] == "," else ", ") + own
    return None, f"#[{name}({own})]"


def field_role(attrs):
    words = [w for a, _, _ in attrs if a[2] in ("arg", "command", "clap", "group") for w in a[3:]]
    return None if {"flatten", "subcommand", "skip", "external_subcommand"} & set(words) else "arg"


def members(tokens, i, end, role, edits):
    while i < end:
        docs, attrs, i = head(tokens, i)
        if i >= end:
            break
        its = field_role(attrs) if role == "arg" else role
        if docs:
            edits.append((docs, attribute(its, docs, attrs) if its else None))
        while i < end and tokens[i][3] != ",":
            if tokens[i][3] == "{":
                stop = match(tokens, i)
                members(tokens, i + 1, stop - 1, "arg", edits)
                i = stop
            elif tokens[i][3] in OPEN:
                i = match(tokens, i)
            elif tokens[i][3] == "<":
                i = generics(tokens, i)
            else:
                i += 1
        i += 1


def generics(tokens, i):
    depth = 0
    while True:
        depth += (tokens[i][3] == "<") - (tokens[i][3] == ">")
        i += 1
        if depth == 0:
            return i


def convert(text):
    if "clap" not in text and "Args" not in text:
        return text
    tokens, edits, i = solid(text), [], 0
    while i < len(tokens):
        docs, attrs, after = head(tokens, i)
        kinds = {w for a, _, _ in attrs if a[2] == "derive" for w in a[3:]} & CLAP
        if not kinds:
            i = max(after, i + 1)
            continue
        if docs:
            new = None if kinds == {"ValueEnum"} else attribute("command", docs, attrs)
            if new and new[0] is None:
                close = next(c for a, _, c in attrs if a[2] == "derive" and CLAP & set(a))
                new = text.index("]", close) + 1, "\n" + new[1]
            edits.append((docs, new))
        i, what = after, None
        while tokens[i][3] not in ("{", ";"):
            what = tokens[i][3] if tokens[i][3] in ("struct", "enum") else what
            i = match(tokens, i) if tokens[i][3] == "(" else i + 1
        if tokens[i][3] == "{":
            end = match(tokens, i)
            role = "arg" if what == "struct" else "value" if "ValueEnum" in kinds else "command"
            members(tokens, i + 1, end - 1, role, edits)
            i = end
    return put(text, edits)


def put(text, edits):
    out = []
    for docs, new in edits:
        for n, (_, a, b, _) in enumerate(docs):
            if new and new[0] is None and n == 0:
                out.append((a, b, new[1]))
            else:
                out.append((text.rfind("\n", 0, a) + 1, text.find("\n", b) + 1, ""))
        if new and new[0]:
            out.append((new[0], new[0], new[1]))
    for a, b, new in sorted(out, reverse=True):
        text = text[:a] + new + text[b:]
    return text
