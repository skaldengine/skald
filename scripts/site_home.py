import re

from site_markdown import esc, highlight, picture_size

AV1 = "video/mp4; codecs=&quot;av01.0.08M.08&quot;"
PHONE = "(max-width: 40rem)"
SIZES = {
    "page": "(min-width: 93rem) 88.5rem, 96vw",
    "most": "(min-width: 93rem) 58rem, (min-width: 48rem) 62vw, 94vw",
    "two": "(min-width: 48rem) 50rem, 94vw",
    "half": "(min-width: 93rem) 50rem, (min-width: 66rem) 54vw, 92vw",
    "third": "(min-width: 93rem) 28rem, (min-width: 48rem) 31vw, 94vw",
    "tile": "(min-width: 93rem) 21rem, (min-width: 60rem) 23vw, 46vw",
}


def picture(media, name, alt, size, eager=False):
    stills = media / "site"
    kind = next((k for k in ("webp", "jpg") if (stills / f"{name}.{k}").exists()), None)
    if not kind:
        return f'<div class="missing" role="img" aria-label="{esc(alt)}"></div>'
    large, small, phone = (stills / f"{name}{end}.{kind}" for end in ("", "-small", "-phone"))
    w, h = picture_size(large)
    several = f"media/site/{small.name} {picture_size(small)[0]}w, media/site/{large.name} {w}w"
    load = 'fetchpriority="high"' if eager else 'loading="lazy" decoding="async"'
    img = (
        f'<img src="media/site/{large.name}" srcset="{several}" sizes="{SIZES[size]}" '
        f'width="{w}" height="{h}" alt="{esc(alt)}" {load}>'
    )
    if not phone.exists():
        return img
    pw, ph = picture_size(phone)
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
