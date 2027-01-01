import importlib.util, re, shutil
from pathlib import Path

import site_home
from site_hub import newest_setup
from site_markdown import markdown

spec = importlib.util.spec_from_file_location("skald_site", Path(__file__).with_name("site.py"))
web = importlib.util.module_from_spec(spec)
spec.loader.exec_module(web)
ROOT, REPO, fill = web.ROOT, web.REPO, web.fill

site_home.SIZES |= {
    "page": "(min-width: 90rem) 86rem, 96vw",
    "most": "(min-width: 70rem) 45rem, 96vw",
    "two": "(min-width: 70rem) 33rem, (min-width: 40rem) 48vw, 96vw",
    "third": "(min-width: 40rem) 21rem, 50vw",
    "thumb": "(min-width: 40rem) 9.5rem, 32vw",
}


def guide(folder, out, values):
    built = (out / "docs/getting-started.html").read_text("utf8")
    page = built[built.index('<div class="page">') : built.index("</body>")]
    title = re.search(r"<title>(.*?) ·", built)[1]
    text = fill((folder / "docs.html").read_text("utf8"), page=page, title=title, **values)
    name = f"draft-{folder.name}.html"
    (out / "docs" / name).write_text(text.replace('"getting-started.html"', f'"{name}"'), "utf8")


def main():
    out, media, site = ROOT / "site/dist", ROOT / "docs/media", ROOT / "site"
    logo = (site / "logo.svg").read_text("utf8").replace("#F4EFE6", "currentColor")
    logo = logo.replace("<svg ", '<svg width="726" height="256" aria-hidden="true" ')
    readme = (ROOT / "README.md").read_text("utf8")
    license = markdown(web.between(readme, "LICENSE"), lambda u: u if ":" in u else f"{REPO}/blob/main/{u}")[0]
    values = dict(logo=logo, download=newest_setup(), license=license, repo=REPO, url=web.URL)
    shutil.rmtree(out / "designs", ignore_errors=True)
    for folder in sorted(p for p in (site / "designs").iterdir() if (p / "index.html").exists()):
        to = out / "designs" / folder.name
        shutil.copytree(folder, to, ignore=shutil.ignore_patterns("docs.html"))
        page = fill(site_home.landing((folder / "index.html").read_text("utf8"), media), **values)
        for file in sorted(set(re.findall(r"media/[\w./-]+", page))):
            (out / file).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(media / file.removeprefix("media/"), out / file)
        page = re.sub(r'(?<=["\s])(media/(?:site|films)/|docs/[\w-]+\.html)', r"../../\1", page)
        if (folder / "docs.html").exists():
            page = page.replace("docs/getting-started.html", f"docs/draft-{folder.name}.html")
            guide(folder, out, values)
        (to / "index.html").write_text(page, "utf8")
    return web.check(out)


if __name__ == "__main__":
    raise SystemExit(not main())
