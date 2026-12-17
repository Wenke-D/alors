"""Install the native binary built by ci::build."""

import argparse
import os
from pathlib import Path
import platform
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("system", nargs="?", choices=("mac", "linux"))
    requested = parser.parse_args().system
    system = platform.system()
    host = {"Darwin": "mac", "Linux": "linux"}.get(system)
    if not host:
        sys.exit(f"[install] unsupported system: {system}")
    if requested and requested != host:
        sys.exit(f"[install] this is {system} — use 'alors install {host}'")

    dest = Path("/usr/local/bin/alors")
    sudo = [] if os.access(dest.parent, os.W_OK) else ["sudo"]
    if not dest.parent.exists():
        subprocess.run([*sudo, "mkdir", "-p", dest.parent], check=True)
    subprocess.run(
        [*sudo, "install", "-m", "755", "target/release/alors", dest], check=True
    )
    print(f"installed -> {dest}")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
