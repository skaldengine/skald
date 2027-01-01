import re, urllib.request

HUB = "https://github.com/skaldengine/hub/releases"
KNOWN = "0.1.3"


def setup(version):
    return f"{HUB}/download/v{version}/skald-hub-{version}-windows-x86_64-setup.exe"


def ask(address, method="GET"):
    request = urllib.request.Request(address, method=method, headers={"User-Agent": "Mozilla/5.0 (website build)"})
    return urllib.request.urlopen(request, timeout=10)


def newest_setup():
    try:
        with ask(f"{HUB}/latest") as page:
            version = re.search(r"/tag/v(\d+\.\d+\.\d+)$", page.url)[1]
        ask(setup(version), "HEAD").close()
        return setup(version)
    except (OSError, TypeError) as e:
        print(f"The newest Hub is not known ({e}), the button loads {KNOWN}")
        return setup(KNOWN)
