import json, re
from pathlib import Path

LIST = Path(__file__).with_name("slow_on_windows.txt")
MARK = "VERDICT "
NEEDED = {"Compile", "Tests"}
END = re.compile(r"test result: FAILED\. \d+ passed; (\d+) failed;")


def red(which, code, text):
    lines = text.splitlines()
    ends = [i for i, line in enumerate(lines) if END.match(line)]
    heads = [i for i, line in enumerate(lines) if line == "failures:"]
    if code == 101 and ends and heads and heads[-1] < ends[-1]:
        names = [line.strip() for line in lines[heads[-1] + 1 : ends[-1]] if line.startswith("    ")]
        if len(names) == int(END.match(lines[ends[-1]])[1]) > 0:
            return [f"{which} {name}" for name in names]
    return [f"{which} (the program itself)"]


def verdict(tests, docs):
    return MARK + json.dumps({"red": sorted(tests), "docs": docs})


def only_known(steps):
    if not NEEDED <= steps.keys() or any(code for name, (code, _) in steps.items() if name != "Tests"):
        return []
    said = [line for line in steps["Tests"][1] if line.startswith(MARK)]
    if not said or not steps["Tests"][0]:
        return []
    last = json.loads(said[-1][len(MARK) :])
    known = set(LIST.read_text("utf8").splitlines())
    return last["red"] if not last["docs"] and set(last["red"]) <= known else []
