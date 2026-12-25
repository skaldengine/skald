import json, os, subprocess, sys, time

EVERY = 90
RUNS = f"repos/{os.environ['GITHUB_REPOSITORY']}/actions"
OWN = int(os.environ["GITHUB_RUN_ID"])
WAITING = ("pending", "queued", "waiting", "requested")


def ask(path, *more):
    answer = subprocess.run(["gh", "api", f"{RUNS}/{path}", *more], capture_output=True, text=True, encoding="utf8")
    return json.loads(answer.stdout or "{}") if answer.returncode == 0 else {}


def red():
    return any(job["conclusion"] == "failure" for job in ask(f"runs/{OWN}/jobs").get("jobs", ()))


def newer():
    runs = ask(f"workflows/full.yml/runs?branch={os.environ['GITHUB_REF_NAME']}&per_page=10").get("workflow_runs", ())
    return any(run["id"] > OWN and run["status"] in WAITING for run in runs)


def main():
    if "--watch" not in sys.argv:
        quiet = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
        subprocess.Popen([sys.executable, __file__, "--watch"], **quiet)
        print("This run stops as soon as one of its jobs has failed and a newer commit waits")
        return
    while not (red() and newer()):
        time.sleep(EVERY)
    ask(f"runs/{OWN}/cancel", "--method", "POST")


main()
