import os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OPTIONS = "-entry numbers -stage compute -target cpp -warnings-disable 39001,41012,39029,30856,41017".split()
STEPS = 101
HOST = (ROOT / "scripts/numbers/host.cpp").read_text("utf8")


def tool(own, names, why):
    found = [os.environ.get(own), *(shutil.which(n) for n in names)]
    if path := next((str(p) for p in found if p and Path(p).is_file()), None):
        return path
    sys.exit(why)


def slangc():
    folder = ROOT / "tools/slang/bin"
    why = "slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)"
    return tool("SKALD_SLANGC", [str(folder / "slangc.exe"), str(folder / "slangc"), "slangc"], why)


def build(source, program):
    if os.name != "nt":
        cxx = tool("CXX", ["c++", "g++", "clang++"], "A C++ compiler is missing. Install g++ or clang")
        return subprocess.run([cxx, "-std=c++17", "-O1", "-w", source, "-o", program], capture_output=True, text=True)
    where = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    ask = [where, "-latest", "-products", "*", "-property", "installationPath"]
    home = subprocess.run(ask, capture_output=True, text=True).stdout.strip() if where.is_file() else ""
    if not home:
        sys.exit("A C++ compiler is missing. Install Visual Studio with C++")
    ready = Path(home) / "VC/Auxiliary/Build/vcvars64.bat"
    call = f'call "{ready}" >nul && cl /nologo /std:c++17 /EHsc /w "{source}" /Fe:"{program}"'
    return subprocess.run(f'cmd /s /c "{call}"', cwd=program.parent, capture_output=True, text=True)


def numbers(name, kinds):
    with tempfile.TemporaryDirectory() as folder:
        to = Path(folder)
        file, made = ROOT / f"scripts/numbers/{name}.slang", to / "numbers.cpp"
        call = [slangc(), file, *OPTIONS, "-I", ROOT / "shaders", "-o", made]
        run = subprocess.run(call, capture_output=True, text=True)
        if run.returncode:
            sys.exit(f"{file.name} does not compile:\n{run.stdout}{run.stderr}")
        field = re.search(r"On_0\* (on_\d+);", made.read_text("utf8"))[1]
        own = ROOT / f"scripts/numbers/{name}.cpp"
        shown = (own.read_text("utf8"), "pictures(*(GlobalParams_0*)all.data());") if own.is_file() else ("", "")
        host = HOST.replace("PICTURES", shown[0]).replace("SHOW", shown[1])
        host = host.replace("SIZE", str(kinds * STEPS * 2)).replace("FIELD", field)
        host = host.replace("KINDS", str(kinds)).replace("STEPS", str(STEPS))
        (to / "main.cpp").write_text(host, "utf8")
        run = build(to / "main.cpp", to / "numbers.exe")
        if run.returncode:
            sys.exit(f"The C++ of {file.name} does not compile:\n{run.stdout[-3000:]}{run.stderr[-3000:]}")
        out = subprocess.run([to / "numbers.exe"], capture_output=True, text=True, check=True).stdout.split()
    flat = [float(x) for x in out]
    return [[flat[(k * STEPS + s) * 2 :][:2] for s in range(STEPS)] for k in range(kinds)]
