"""Tag the CLI or VS Code extension and push it to trigger its release workflow."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", nargs="?", choices=("cli", "vscode"), default="cli")
    target = parser.parse_args().target

    if git("status", "--porcelain"):
        sys.exit("[publish] working tree is dirty — commit before releasing")
    if git("rev-parse", "--abbrev-ref", "HEAD") != "main":
        sys.exit("[publish] not on main — releases are cut from main")

    if target == "vscode":
        manifest = Path("editors/vscode/package.json")
        tag = "vscode-v" + json.loads(manifest.read_text())["version"]
    else:
        manifest = Path("Cargo.toml")
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
        )
        package, = json.loads(metadata)["packages"]
        tag = "v" + package["version"]
    if git("tag", "--list", tag):
        sys.exit(f"[publish] {tag} already exists — bump the version in {manifest} first")

    print(f"[publish] releasing {tag}", flush=True)
    git("tag", tag)
    git("push", "origin", "main")
    git("push", "origin", tag)
    print("[publish] pushed — follow the release on GitHub Actions:")
    print("  https://github.com/Wenke-D/alors/actions")
    if target == "vscode":
        print("[publish] check the version after Marketplace validation:")
        print("  https://marketplace.visualstudio.com/items?itemName=wenke.alors")
        return
    print("[publish] once it's green, add the highlights on top of the auto notes:")
    print(f"  https://github.com/Wenke-D/alors/releases/tag/{tag}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
