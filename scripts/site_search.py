import html
import json
import re
from collections import Counter

from site_markdown import esc, picture_size

CONFIRM = ""
LONGEST = 155
SHORTEST = 70
OWN = {
    "2d": "2D games with the Skald Engine: pictures, tiles, bodies and lamps in a flat scene, with the same objects, "
    "scripts and menus as in 3D.",
    "ai": "How characters find their way, notice things and decide what to do: navigation, senses and behaviour from "
    "a text file.",
    "cli": "Every command of the program skald with its arguments, an example and the shape of its answer.",
    "first-3d-game": "Make a small 3D action game in about fifteen minutes: three waves of opponents, a blow, a "
    "dodge, winning and losing.",
    "first-story-game": "Make a small story game: a conversation with answers, a quest, something to find, and a "
    "decision at the end.",
    "from-godot": "Skald for people who know Godot: what nodes, scenes and GDScript are called here, how a day of "
    "work differs, and what is missing.",
    "from-unity": "Skald for people who know Unity: what GameObjects, prefabs and C# scripts are called here, how a "
    "day of work differs, and what is missing.",
    "from-unreal": "Skald for people who know Unreal: what actors, levels and Blueprints are called here, how a day "
    "of work differs, and what is missing.",
    "getting-started": "Install the Skald Engine and make your first game, from the download to a changed and "
    "finished game of your own, in about twenty minutes.",
    "materials": "Stones, walls and floors that look as if they had been there for years: earth at the foot, damp "
    "edges, moss, dust and needles.",
    "performance": "Frame rate and memory: what the engine does by itself, how to set a target, and how to "
    "find what costs time.",
    "riding": "Horses with weight: gaits, stopping, jumping, fright and tiredness, with the module skald/mount.",
    "scripting": "Write the rules of a game in Luau: every function, value and event that a script of the Skald "
    "Engine can use.",
    "seeing": "Commands that tell a coding agent in words and numbers what is in the picture of a game and what is "
    "wrong with it.",
    "testing": "Check every file, let bots play the game, compare pictures and repeat what happened: the test "
    "commands of Skald.",
    "transparency": "Glass, veils and decals: three keys of a material for windows, bottles, ice, curtains and marks "
    "on a surface.",
    "weather": "A sky that follows the time of day, clouds you can fly through, rain, snow and lightning, from two "
    "tables in a scene.",
}


def shorten(text, most=LONGEST):
    if len(text) <= most:
        return text
    return text[: most - 1].rsplit(" ", 1)[0].rstrip(" ,;:.(-–") + "…"


def about(name, body):
    if name in OWN:
        return OWN[name]
    said = ""
    for part in re.findall(r"(?<!<blockquote>)<p>(.*?)</p>", body, re.S):
        text = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", part))).strip()
        for sentence in re.split(r"(?<=[.!?])\s+", text):
            if sentence.endswith(":") or not sentence:
                continue
            longer = f"{said} {sentence}".strip()
            if len(longer) > LONGEST:
                return said if len(said) >= SHORTEST else shorten(longer)
            said = longer
        if len(said) >= SHORTEST:
            break
    return said


def facts(text, url, repo, version):
    return {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Skald Engine",
        "alternateName": "Skald",
        "description": text,
        "url": url,
        "image": f"{url}media/site/hero.jpg",
        "screenshot": f"{url}media/site/editor.webp",
        "applicationCategory": "DeveloperApplication",
        "applicationSubCategory": "Game engine",
        "operatingSystem": "Windows",
        **({"softwareVersion": version} if version else {}),
        "downloadUrl": f"{repo}/releases/latest",
        "softwareHelp": f"{url}docs/getting-started.html",
        "license": "https://www.apache.org/licenses/LICENSE-2.0",
        "isAccessibleForFree": True,
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
        "sameAs": [repo],
    }


def named(page):
    title = re.search(r"<title>(.*?)</title>", page)[1]
    return title, re.search(r'<meta name="description" content="([^"]*)">', page)[1]


def head(page, path, url, repo, media, version=""):
    title, text = named(page)
    address = url + path.removesuffix("index.html")
    w, h = picture_size(media / "site/hero.jpg")
    share = {
        "og:type": "article" if path.startswith("docs/") else "website",
        "og:site_name": "Skald Engine",
        "og:title": title,
        "og:description": text,
        "og:url": address,
        "og:image": f"{url}media/site/hero.jpg",
        "og:image:width": w,
        "og:image:height": h,
        "og:image:alt": "A turquoise river between mossy cliffs in Klamm, a game made with Skald",
    }
    lines = [f'<link rel="canonical" href="{address}">']
    lines += [f'<meta property="{k}" content="{v}">' for k, v in share.items()]
    lines += ['<meta name="twitter:card" content="summary_large_image">']
    if path == "index.html":
        if CONFIRM:
            lines.append(f'<meta name="google-site-verification" content="{esc(CONFIRM)}">')
        data = json.dumps(facts(html.unescape(text), url, repo, version), ensure_ascii=False).replace("<", "\\u003c")
        lines.append(f'<script type="application/ld+json">{data}</script>')
    return page.replace("<!-- search -->", "\n".join(lines))


def sitemap(out, names, url):
    places = [url, *(f"{url}docs/{n}.html" for n in names)]
    rows = "".join(f"<url><loc>{esc(p)}</loc></url>\n" for p in places)
    kind = 'xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"'
    text = f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset {kind}>\n{rows}</urlset>\n'
    (out / "sitemap.xml").write_text(text, "utf8")
    (out / "robots.txt").write_text(f"User-agent: *\nAllow: /\n\nSitemap: {url}sitemap.xml\n", "utf8")


def check(out, url):
    bad, titles, texts = [], Counter(), Counter()
    listed = re.findall(r"<loc>(.*?)</loc>", (out / "sitemap.xml").read_text("utf8"))
    for place in listed:
        file = out / (place.removeprefix(url) or "index.html")
        page = file.read_text("utf8") if file.is_file() else ""
        if f'<link rel="canonical" href="{place}">' not in page:
            bad.append(f"sitemap.xml: {place} is not the address its page names")
            continue
        title, text = map(html.unescape, named(page))
        titles[title] += 1
        texts[text] += 1
        if not 40 <= len(text) <= LONGEST:
            bad.append(f"{file.name}: its description has {len(text)} characters")
    bad += [f"two pages are called {t}" for t, n in titles.items() if n > 1]
    return bad + [f"two pages have the description {t}" for t, n in texts.items() if n > 1]
