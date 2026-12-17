"""Tag the version built by CI and push it to trigger the release workflow."""

import json
import subprocess
import sys


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def main():
    if git("status", "--porcelain"):
        sys.exit("[publish] working tree is dirty — commit before releasing")
    if git("rev-parse", "--abbrev-ref", "HEAD") != "main":
        sys.exit("[publish] not on main — releases are cut from main")

    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    )
    package, = json.loads(metadata)["packages"]
    tag = "v" + package["version"]
    if git("tag", "--list", tag):
        sys.exit(f"[publish] {tag} already exists — bump the version in Cargo.toml first")

    print(f"[publish] releasing {tag}", flush=True)
    git("tag", tag)
    git("push", "origin", "main")
    git("push", "origin", tag)
    print("[publish] pushed — Actions is building the binaries:")
    print("  https://github.com/Wenke-D/alors/actions")
    print("[publish] once it's green, add the highlights on top of the auto notes:")
    print(f"  https://github.com/Wenke-D/alors/releases/tag/{tag}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
