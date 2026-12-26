import html
import re
import struct

esc = html.escape

STR = r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\''
NUM = r"(?<![\w.])-?\d+(?:\.\d+)?(?:e-?\d+)?(?![\w.])"
LANG = {
    "lua": [
        ("c", r"--[^\n]*"),
        ("s", STR),
        (
            "k",
            r"\b(?:and|break|do|else|elseif|end|false|for|function|if|"
            r"in|local|nil|not|or|repeat|return|then|true|until|while)\b",
        ),
        ("n", NUM),
        ("f", r"\b\w+(?=[({])"),
    ],
    "toml": [
        ("c", r"#[^\n]*"),
        ("h", r"(?m:^\[\[?[^\]\n]+\]\]?)"),
        ("s", STR),
        ("k", r"\b(?:true|false)\b"),
        ("f", r"[\w.]+(?=\s*=)"),
        ("n", NUM),
    ],
    "json": [("f", r'"(?:\\.|[^"\\\n])*"(?=\s*:)'), ("s", STR), ("k", r"\b(?:true|false|null)\b"), ("n", NUM)],
    "sh": [
        ("c", r"(?m:(?:^|(?<=\s))#[^\n]*)"),
        ("s", STR),
        ("k", r"\b(?:skald|cargo|git|cd|sed|python)\b(?=[ ])"),
        ("f", r"(?<=\s)--?[a-zA-Z][\w-]*"),
    ],
}
LANG["console"] = [("p", r"(?m:^\$ )")] + LANG["sh"]


def highlight(code, lang):
    rules = LANG.get(lang)
    if not rules:
        return esc(code, False)
    rx = re.compile("|".join(f"(?P<{n}{i}>{r})" for i, (n, r) in enumerate(rules)))
    out, at = [], 0
    for m in rx.finditer(code):
        out += [esc(code[at : m.start()], False), f'<span class="{m.lastgroup[0]}">{esc(m[0], False)}</span>']
        at = m.end()
    return "".join(out) + esc(code[at:], False)


def jpeg_size(p):
    d, i = p.read_bytes(), 2
    while i < len(d):
        kind, n = d[i + 1], struct.unpack(">H", d[i + 2 : i + 4])[0]
        if 0xC0 <= kind <= 0xCF and kind not in (0xC4, 0xC8, 0xCC):
            h, w = struct.unpack(">HH", d[i + 5 : i + 9])
            return w, h
        i += 2 + n
    raise ValueError(p)


def webp_size(p):
    d = p.read_bytes()[:30]
    if d[12:16] == b"VP8 ":
        w, h = struct.unpack("<HH", d[26:30])
        return w & 0x3FFF, h & 0x3FFF
    if d[12:16] == b"VP8X":
        return int.from_bytes(d[24:27], "little") + 1, int.from_bytes(d[27:30], "little") + 1
    raise ValueError(p)


def picture_size(p):
    return webp_size(p) if p.suffix == ".webp" else jpeg_size(p)


def plain(s):
    s = re.sub(r"!?\[((?:`[^`]*`|[^\]])*)\]\([^)]*\)", r"\1", s)
    return re.sub(r"\*\*|(?<!\w)\*|\*(?!\w)|`", "", s).replace("\\|", "|")


def slug(s):
    return re.sub(r"[^\w\- ]", "", plain(s).lower()).replace(" ", "-")


def inline(s, link=lambda u: u):
    keep = []

    def hold(x):
        keep.append(x)
        return f"\0{len(keep) - 1}\0"

    s = re.sub(r"`([^`]+)`", lambda m: hold(f"<code>{esc(m[1].replace(chr(92) + '|', '|'), False)}</code>"), s)
    s = esc(s, False).replace("\\|", "|")
    s = re.sub(
        r"!\[([^\]]*)\]\(([^)]+)\)", lambda m: f'<img src="{esc(link(m[2]))}" alt="{esc(m[1])}" loading="lazy">', s
    )
    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: f'<a href="{esc(link(m[2]))}">{m[1]}</a>', s)
    s = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", s)
    s = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", s)
    while "\0" in s:
        s = re.sub(r"\0(\d+)\0", lambda m: keep[int(m[1])], s)
    return s


def cells(row):
    return [c.strip() for c in re.split(r"(?<!\\)\|", re.sub(r"^\||(?<!\\)\|$", "", row.strip()))]


def markdown(text, link=lambda u: u):
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    L, out, heads, used, i = text.split("\n"), [], [], {}, 0

    def note(s):
        if heads:
            heads[-1][3] += " " + plain(s)

    while i < len(L):
        l = L[i]
        if not l.strip():
            i += 1
        elif l.startswith("```"):
            j = next(k for k in range(i + 1, len(L)) if L[k].startswith("```"))
            lang, code = l[3:].strip(), "\n".join(L[i + 1 : j])
            out.append(f'<pre tabindex="0"><code>{highlight(code, lang)}</code></pre>')
            note(code)
            i = j + 1
        elif m := re.match(r"(#{1,4}) (.+)", l):
            n, t = len(m[1]), m[2].strip()
            a = slug(t)
            used[a] = used.get(a, -1) + 1
            a += f"-{used[a]}" if used[a] else ""
            heads.append([n, a, plain(t), ""])
            anchor = "" if n == 1 else f'<a class="anchor" href="#{a}" aria-label="Link to this section">#</a>'
            out.append(f'<h{n} id="{a}">{inline(t, link)}{anchor}</h{n}>')
            i += 1
        elif l.startswith("|"):
            rows = []
            while i < len(L) and L[i].startswith("|"):
                rows.append(cells(L[i]))
                i += 1
            head, body = rows[0], rows[2:]
            w = len(head)
            assert all(len(r) == w for r in body), f"table with uneven rows: {head}"
            th = (
                "<thead><tr>" + "".join(f'<th scope="col">{inline(c, link)}</th>' for c in head) + "</tr></thead>"
                if any(head)
                else ""
            )
            tb = "".join("<tr>" + "".join(f"<td>{inline(c, link)}</td>" for c in r) + "</tr>" for r in body)
            out.append(
                f'<div class="table" tabindex="0" role="region" '
                f'aria-label="{esc(plain(heads[-1][2] if heads else "Table"))}">'
                f"<table>{th}<tbody>{tb}</tbody></table></div>"
            )
            [note(" ".join(r)) for r in body]
        elif l.startswith("> "):
            out.append(f"<blockquote><p>{inline(l[2:], link)}</p></blockquote>")
            note(l[2:])
            i += 1
        elif m := re.match(r"(- |\d+\. )", l):
            tag = "ul" if m[1] == "- " else "ol"
            items = []
            while i < len(L) and L[i].strip():
                if k := re.match(r"(?:- |\d+\. )(.*)", L[i]):
                    items.append(k[1])
                else:
                    items[-1] += " " + L[i].strip()
                i += 1
            out.append(f"<{tag}>" + "".join(f"<li>{inline(t, link)}</li>" for t in items) + f"</{tag}>")
            [note(t) for t in items]
        else:
            p = []
            while i < len(L) and L[i].strip() and not re.match(r"```|#{1,4} |\||> |- |\d+\. ", L[i]):
                p.append(L[i].strip())
                i += 1
            out.append(f"<p>{inline(' '.join(p), link)}</p>")
            note(" ".join(p))
    return "\n".join(out), heads
