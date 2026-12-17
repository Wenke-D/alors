#!/bin/sh
set -e

dest=/usr/local/bin/alors
if ! cp target/release/alors "$dest" 2>/dev/null; then
    echo "writing $dest needs elevated permissions..."
    sudo install -m 755 target/release/alors "$dest"
fi
echo "installed -> $dest"
