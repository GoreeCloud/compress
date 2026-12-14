#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
binary="$1"
tmp=$(mktemp -d)
trap 'rm -r -- "$tmp"' EXIT
mkdir -p "$tmp/input/docs"
printf abc > "$tmp/input/docs/readme.txt"
tar --format=ustar -cf "$tmp/sample.tar" -C "$tmp/input" docs
"$binary" list-ustar < "$tmp/sample.tar" > "$tmp/result"
grep -Fx 'entries=2 scope=ustar-inventory content_verified=false' "$tmp/result"
grep -Fx 'directory size=0 name="docs/"' "$tmp/result"
grep -Fx 'file size=3 name="docs/readme.txt"' "$tmp/result"
echo 'GNU tar interoperability passed'
