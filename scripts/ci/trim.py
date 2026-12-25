import argparse, json, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main():
    ask = argparse.ArgumentParser(description="Takes our own crates out of a target folder before it goes into a cache")
    ask.add_argument("profile")
    ask.add_argument("--target", default="target")
    args = ask.parse_args()
    meta = subprocess.run(["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"], cwd=ROOT,
                          check=True, capture_output=True).stdout  # fmt: skip
    own = [a for p in json.loads(meta)["packages"] for a in ("-p", p["name"])]
    call = ["cargo", "clean", "--offline", "--profile", args.profile, "--target-dir", args.target, *own]
    subprocess.run(call, cwd=ROOT, check=True)


main()
