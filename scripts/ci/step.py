import argparse, json, os, shutil, subprocess, sys, time
from pathlib import Path


def folder():
    path = Path(os.environ.get("RUNNER_TEMP", "target")) / "steps"
    path.mkdir(parents=True, exist_ok=True)
    return path


def failed(name):
    kept = folder() / f"{name}.json"
    return not kept.is_file() or json.loads(kept.read_text("utf8"))["code"] != 0


def main():
    ask = argparse.ArgumentParser(description="Runs a command and keeps answer and time for summary.py. Never fails")
    ask.add_argument("name")
    ask.add_argument("--after", help="do nothing if this earlier step failed")
    ask.epilog = "The command follows after --"
    split = sys.argv.index("--")
    args, command = ask.parse_args(sys.argv[1:split]), sys.argv[split + 1 :]
    if args.after and failed(args.after):
        print(f"{args.name}: left out, because {args.after} failed")
        return
    start = time.monotonic()
    log = folder() / f"{args.name}.log"
    with log.open("wb") as out:
        program = shutil.which(command[0]) or command[0]
        run = subprocess.Popen([program, *command[1:]], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        for line in run.stdout:
            out.write(line)
            sys.stdout.buffer.write(line)
            sys.stdout.buffer.flush()
        code = run.wait()
    result = {"command": " ".join(command), "code": code, "seconds": round(time.monotonic() - start)}
    log.with_suffix(".json").write_text(json.dumps(result), "utf8")
    if out := os.environ.get("GITHUB_OUTPUT"):
        Path(out).open("a", encoding="utf8").write(f"ok={str(code == 0).lower()}\n")
    print(f"{args.name}: exit code {code} after {result['seconds']} s")


if __name__ == "__main__":
    main()
