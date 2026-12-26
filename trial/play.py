import json, os, pathlib, shutil, subprocess, sys, time

skald = str(pathlib.Path(sys.argv[1]).resolve())
here = pathlib.Path(__file__).resolve().parent
top = pathlib.Path(sys.argv[2]).resolve()
out = here.parent / "trial-out"
shutil.rmtree(top, ignore_errors=True)
top.mkdir(parents=True)
out.mkdir(exist_ok=True)
env = dict(os.environ, SKALD=skald, SKALD_HOME=str(here.parent), APPDATA=str(top / "user"), XDG_CONFIG_HOME=str(top / "user"))
log = open(out / "log.md", "w", encoding="utf-8")
count = {"call": 0, "run": 0, "write": 0, "read": 0}
began = time.time()


def say(text):
    print(text, flush=True)
    log.write(text + "\n")
    log.flush()


class Agent:
    def __init__(self, folder, name):
        words = [skald, "mcp"]
        self.child = subprocess.Popen(words, cwd=folder, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.n = 0
        hello = {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": name, "version": "1"}}
        say("### initialize\n" + json.dumps(self.ask("initialize", hello), indent=1, ensure_ascii=False))
        self.child.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.child.stdin.flush()

    def ask(self, method, params):
        self.n += 1
        self.child.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.child.stdin.flush()
        line = self.child.stdout.readline()
        answer = json.loads(line)
        return answer.get("result", answer)


def run(words, folder):
    p = subprocess.run(words, cwd=folder, env=env, capture_output=True, text=True, shell=isinstance(words, str))
    return f"exit {p.returncode}\n{p.stdout}{p.stderr}"


agent = editor = None
folder = top
for file in sorted((here / "steps").glob("*.json")):
    for step in json.loads(file.read_text(encoding="utf-8")):
        t = time.time()
        if "note" in step:
            say(f"\n## {step['note']}")
            continue
        if "cd" in step:
            folder = top / step["cd"]
        elif "run" in step:
            count["run"] += 1
            line = step["run"]
            said = run(line.replace("skald ", skald + " ", 1) if line.startswith("skald ") else line, folder)
            say(f"\n### run `{line}` ({time.time() - t:.1f} s)\n{said}")
        elif "write" in step:
            count["write"] += 1
            to = folder / step["write"]
            to.parent.mkdir(parents=True, exist_ok=True)
            text = step["text"]
            to.write_text("\n".join(text) + "\n" if isinstance(text, list) else text, encoding="utf-8")
            say(f"\n### write {step['write']}")
        elif "read" in step:
            count["read"] += 1
            say(f"\n### read {step['read']}\n" + (folder / step["read"]).read_text(encoding="utf-8"))
        elif "editor" in step:
            steps = top / "hold.json"
            steps.write_text(json.dumps(step["editor"]))
            words = [skald, "edit", "--no-gpu", "--script", str(steps)]
            said = open(out / "editor.txt", "w")
            editor = subprocess.Popen(words, cwd=folder, env=env, stdout=said, stderr=said)
            while not (folder / "cache/dev.json").exists() and editor.poll() is None:
                time.sleep(0.05)
            say(f"\n### the editor is open ({time.time() - t:.1f} s)")
        elif "ends" in step:
            say(f"\n### the editor ended with {editor.wait(200)}\n" + (out / "editor.txt").read_text()[-3000:])
        elif "agent" in step:
            agent = Agent(folder, step["agent"])
        elif "tools" in step:
            for tool in agent.ask("tools/list", {})["tools"]:
                say(json.dumps(tool, ensure_ascii=False))
        elif "call" in step:
            count["call"] += 1
            got = agent.ask("tools/call", {"name": step["call"], "arguments": step.get("args", {})})
            text = "\n".join(c.get("text", f"[{c['type']}]") for c in got.get("content", [])) or json.dumps(got)
            bad = " **ERROR**" if got.get("isError") or "error" in got else ""
            say(f"\n### call {step['call']} {json.dumps(step.get('args', {}), ensure_ascii=False)} ({time.time() - t:.2f} s){bad}\n{text}")
say(f"\n{count}, {time.time() - began:.0f} s")
if agent:
    agent.child.stdin.close()
if editor and editor.poll() is None:
    editor.kill()
