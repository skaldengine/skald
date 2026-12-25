import re

from site_markdown import cells, esc, highlight, inline, jpeg_size

AV1 = "video/mp4; codecs=&quot;av01.0.08M.08&quot;"
PHONE = "(max-width: 40rem)"
SIZES = {"wide": "(min-width: 84rem) 80rem, 92vw", "half": "(min-width: 84rem) 39rem, (min-width: 48rem) 45vw, 92vw"}


def picture(media, name, alt, size, eager=False):
    stills = media / "site"
    large, small, phone = (stills / f"{name}{end}.jpg" for end in ("", "-small", "-phone"))
    if not large.exists():
        return f'<div class="missing" role="img" aria-label="{esc(alt)}"></div>'
    w, h = jpeg_size(large)
    several = f"media/site/{small.name} {jpeg_size(small)[0]}w, media/site/{large.name} {w}w"
    load = 'fetchpriority="high"' if eager else 'loading="lazy" decoding="async"'
    img = (
        f'<img src="media/site/{large.name}" srcset="{several}" sizes="{SIZES[size]}" '
        f'width="{w}" height="{h}" alt="{esc(alt)}" {load}>'
    )
    if not phone.exists():
        return img
    pw, ph = jpeg_size(phone)
    source = f'<source media="{PHONE}" srcset="media/site/{phone.name}" width="{pw}" height="{ph}">'
    return f"<picture>{source}{img}</picture>"


def film(media, name, alt, size, eager=False):
    still = picture(media, name, alt, size, eager)
    sources = []
    for end, only in (("-small", f' media="{PHONE}"'), ("", "")):
        for kind, mime in (("-av1", AV1), ("", "video/mp4")):
            file = f"{name}{end}{kind}.mp4"
            if (media / "films" / file).exists():
                sources.append(f'<source src="media/films/{file}" type="{mime}"{only}>')
    if not sources:
        return f'<div class="film">{still}</div>'
    video = '<video muted loop playsinline preload="none" aria-hidden="true" tabindex="-1">'
    return f'<div class="film">{still}{video}{"".join(sources)}</video></div>'


def measured(text, link):
    rows = [cells(line) for line in text.splitlines() if line.startswith("|")]
    head, body = rows[0], rows[2:]
    keep = [head.index(name) for name in ("Scene", "Output", "Frames per second", "Slowest 1 %")]
    top = "".join(f'<th scope="col">{esc(head[k])}</th>' for k in keep)
    lines = "".join("<tr>" + "".join(f"<td>{inline(row[k], link)}</td>" for k in keep) + "</tr>" for row in body)
    return f"<table><thead><tr>{top}</tr></thead><tbody>{lines}</tbody></table>"


def landing(text, media):
    show = {"picture": picture, "film": film}
    text = re.sub(
        r'\{\{(picture|film) (\S+) (\w+) "([^"]*)"( eager)?\}\}',
        lambda m: show[m[1]](media, m[2], m[4], m[3], bool(m[5])),
        text,
    )
    return re.sub(
        r"\{\{code (\w+)\n(.*?)\n\}\}",
        lambda m: f'<pre tabindex="0"><code>{highlight(m[2], m[1])}</code></pre>',
        text,
        flags=re.S,
    )
