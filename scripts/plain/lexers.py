import io
import re
import tokenize
from pathlib import Path

COMMENTS = {"comment", "doc"}

RUST = re.compile(
    r"""
    (?P<ws>\s+)
  | (?P<line>//[^\n]*)
  | (?P<block>/\*)
  | (?P<raw>(?:b|c)?r(?P<h>\#*)")
  | (?P<str>(?:b|c)?"(?:[^"\\]|\\.)*")
  | (?P<char>b?'(?:[^'\\\n]|\\(?:[^xu]|x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}))')
  | (?P<life>'[^\W\d]\w*)
  | (?P<num>\d(?:\w|\.(?=\d)|(?<=[eE])[+-](?=\d))*)
  | (?P<id>(?:r\#)?[^\W\d]\w*)
  | (?P<punct>.)
    """,
    re.X | re.S,
)
SLANG = re.compile(
    r"""
    (?P<ws>\s+)
  | (?P<line>//(?:\\\r?\n|[^\n])*)
  | (?P<block>/\*.*?\*/)
  | (?P<str>"(?:[^"\\\n]|\\.)*")
  | (?P<char>'(?:[^'\\\n]|\\.)+')
  | (?P<num>\.?\d(?:\w|\.|(?<=[eE])[+-](?=\d))*)
  | (?P<id>[^\W\d]\w*)
  | (?P<punct>.)
    """,
    re.X | re.S,
)
LUAU = re.compile(
    r"""
    (?P<ws>\s+)
  | (?P<block>--\[(?P<e>=*)\[.*?\](?P=e)\])
  | (?P<line>--[^\n]*)
  | (?P<long>\[(?P<f>=*)\[.*?\](?P=f)\])
  | (?P<str>"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')
  | (?P<tick>`)
  | (?P<num>\.?\d(?:\w|\.(?!\.)|(?<=[eE])[+-](?=\d))*)
  | (?P<id>[^\W\d]\w*)
  | (?P<punct>.)
    """,
    re.X | re.S,
)
TOML = re.compile(
    r"""
    (?P<ws>\s+)
  | (?P<line>\#[^\n]*)
  | (?P<long>\"\"\"(?:[^\\]|\\.)*?\"{3,5}|'''.*?'{3,5})
  | (?P<str>"(?:[^"\\\n]|\\.)*"|'[^'\n]*')
  | (?P<id>[\w+-]+)
  | (?P<punct>.)
    """,
    re.X | re.S,
)


def nested(text, at):
    depth, i = 0, at
    while True:
        a, b = text.find("/*", i), text.find("*/", i)
        if b < 0:
            raise ValueError("a block comment never ends")
        if 0 <= a < b:
            depth, i = depth + 1, a + 2
        else:
            depth, i = depth - 1, b + 2
            if depth == 0:
                return i


def is_doc(s):
    if s.startswith("///"):
        return not s.startswith("////")
    if s.startswith("/**"):
        return not s.startswith("/***") and s != "/**/"
    return s.startswith(("//!", "/*!"))


def rust(text):
    out, i = [], 0
    if text.startswith("#!") and not re.match(r"#!\s*\[", text):
        i = text.find("\n") + 1 or len(text)
        out.append(("shebang", 0, i))
    while i < len(text):
        m = RUST.match(text, i)
        kind, end = m.lastgroup, m.end()
        if kind == "h":
            kind = "raw"
        if m["raw"]:
            close = '"' + m["h"]
            kind, end = "str", text.index(close, end) + len(close)
        elif kind == "block":
            end = nested(text, i)
        if kind in ("line", "block"):
            kind = "doc" if is_doc(text[i:end]) else "comment"
        out.append((kind, i, end))
        i = end
    return out


def slang(text):
    return [
        ("comment" if m.lastgroup in ("line", "block") else m.lastgroup, *m.span()) for m in SLANG.finditer(text)
    ]


def luau(text, i=0, out=None, inside=False):
    out, depth = [] if out is None else out, 0
    while i < len(text):
        m = LUAU.match(text, i)
        kind, end = m.lastgroup, m.end()
        if kind == "tick":
            i = tick(text, i, out)
            continue
        if m["block"] or kind == "line":
            kind = "directive" if text.startswith("--!", i) else "comment"
        elif m["long"]:
            kind = "str"
        out.append((kind, i, end))
        depth += {"{": 1, "}": -1}.get(m[0], 0)
        i = end
        if inside and depth == 0:
            return i
    return out


def tick(text, i, out):
    start, i = i, i + 1
    while text[i] != "`":
        if text[i] == "{":
            out.append(("str", start, i))
            start = i = luau(text, i, out, True)
        else:
            i += 2 if text[i] == "\\" else 1
    out.append(("str", start, i + 1))
    return i + 1


def toml(text):
    kinds = {"line": "comment", "long": "str"}
    return [(kinds.get(m.lastgroup, m.lastgroup), *m.span()) for m in TOML.finditer(text)]


def python(text):
    starts = [0]
    for line in text.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))
    names = {tokenize.COMMENT: "comment", tokenize.NAME: "id", tokenize.STRING: "str", tokenize.NUMBER: "num"}
    names |= {tokenize.FSTRING_START: "str", tokenize.FSTRING_MIDDLE: "str", tokenize.FSTRING_END: "str"}
    out, at = [], 0
    for t in tokenize.generate_tokens(io.StringIO(text).readline):
        a, b = starts[t.start[0] - 1] + t.start[1], starts[min(t.end[0], len(starts)) - 1] + t.end[1]
        if t.type in (tokenize.INDENT, tokenize.DEDENT, tokenize.ENDMARKER, tokenize.NEWLINE, tokenize.NL) or b <= a:
            continue
        if t.type == tokenize.FSTRING_MIDDLE:
            continue
        if a > at:
            gap = text[at:a]
            out.append(("ws" if gap.isspace() else "str", at, a))
        kind = "shebang" if a == 0 and text.startswith("#!") else names.get(t.type, "punct")
        out.append((kind, a, b))
        at = b
    if at < len(text):
        out.append(("ws", at, len(text)))
    return out


LEXERS = {".rs": rust, ".slang": slang, ".luau": luau, ".py": python, ".toml": toml}


def read(path):
    with open(path, encoding="utf8") as f:
        return f.read()


def shell(text):
    out, i, start, docs = [], 0, 0, []
    word = True
    while i < len(text):
        c = text[i]
        if c == "#" and word and not (i == 0 and text.startswith("#!")):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            out += [("code", start, i)] if i > start else []
            out.append(("comment", i, end))
            i = start = end
            continue
        if i == 0 and text.startswith("#!"):
            i = text.find("\n")
            continue
        if c == "\\":
            i += 2
        elif c == "'":
            i = text.index("'", i + 1) + 1
        elif c == '"':
            i = quoted(text, i)
        elif m := re.match(r"<<-?\s*(['\"]?)(\w+)\1", text[i:]):
            docs.append(m[2])
            i += m.end()
        elif c == "\n" and docs:
            for name in docs:
                i = re.compile(rf"^\s*{name}$", re.M).search(text, i).end()
            docs = []
        else:
            i += 1
        word = c in " \t\n;|&("
    return out + ([("code", start, len(text))] if start < len(text) else [])


def quoted(text, i):
    i += 1
    while text[i] != '"':
        if text.startswith("$(", i):
            depth, i = 1, i + 2
            while depth:
                if text[i] == '"':
                    i = quoted(text, i)
                    continue
                if text[i] == "'":
                    i = text.index("'", i + 1)
                depth += {"(": 1, ")": -1}.get(text[i], 0)
                i += 1
        else:
            i += 2 if text[i] == "\\" else 1
    return i + 1


POWER = re.compile(
    r"""
    (?P<block><\#.*?\#>)
  | (?P<here>@"\n.*?\n"@|@'\n.*?\n'@)
  | (?P<str>"(?:[^"`]|`.|"")*"|'(?:[^']|'')*')
  | (?P<word>(?:[^\s"'\#;(){}<@`]|`.|(?<=[^\s;(){}])\#)+)
  | (?P<line>\#[^\n]*)
  | (?P<other>\s+|.)
    """,
    re.X | re.S,
)


def powershell(text):
    kinds = {"block": "comment", "line": "comment"}
    return [(kinds.get(m.lastgroup, "code"), *m.span()) for m in POWER.finditer(text)]


def lines(text):
    out, at = [], 0
    for line in text.splitlines(keepends=True):
        body = line.rstrip("\n")
        out.append(("comment" if body.lstrip().startswith("#") else "code", at, at + len(body)))
        at += len(line)
        if len(body) < len(line):
            out.append(("ws", at - 1, at))
    return out


YAML = re.compile(r"""(?P<str>(?<![\w])"(?:[^"\\]|\\.)*"|(?<![\w])'(?:[^']|'')*')|(?P<comment>(?<!\S)#.*)""")


def yaml(text):
    out, at, block = [], 0, None
    for line in text.splitlines(keepends=True):
        body = line.rstrip("\n")
        deep = len(body) - len(body.lstrip())
        if block is not None and body.strip() and deep <= block:
            block = None
        end = len(body)
        if block is None:
            end = next((m.start() for m in YAML.finditer(body) if m.lastgroup == "comment"), end)
            if re.search(r"(?:^|[:\-]\s+)[|>][+\-\d]*\s*$", body[:end]):
                block = deep
        ends = at + end, at + len(body), at + len(line)
        out += [("code", at, ends[0]), ("comment", ends[0], ends[1]), ("ws", ends[1], ends[2])]
        at = ends[2]
    return [t for t in out if t[1] < t[2]]


LEXERS |= {".yml": yaml, ".yaml": yaml, ".sh": shell, ".ps1": powershell}
LEXERS |= dict.fromkeys((".gitattributes", ".gitignore", ".dockerignore"), lines)
LEXERS["Dockerfile"] = lines


def kind(path):
    p = Path(path)
    return p.name if p.name in LEXERS else p.suffix


def tokens(path, text=None):
    return LEXERS[kind(path)](read(path) if text is None else text)
