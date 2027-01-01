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
    "full": "100vw",
    "most": "(min-width: 60rem) 62vw, 100vw",
    "two": "(min-width: 48rem) 50vw, 100vw",
    "three": "(min-width: 48rem) 34vw, 100vw",
    "four": "(min-width: 60rem) 25vw, 80vw",
}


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
        shutil.copytree(folder, to)
        page = fill(site_home.landing((folder / "index.html").read_text("utf8"), media), **values)
        for file in sorted(set(re.findall(r"media/[\w./-]+", page))):
            (out / file).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(media / file.removeprefix("media/"), out / file)
        page = re.sub(r'(?<=["\s])(media/(?:site|films)/|docs/[\w-]+\.html)', r"../../\1", page)
        (to / "index.html").write_text(page, "utf8")
    return web.check(out)


if __name__ == "__main__":
    raise SystemExit(not main())
