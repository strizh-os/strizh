#!/bin/bash
# Sends tune-app to the Windows machine and does there what is asked: check, test, build or lab. Only what matters of the output is shown.
cd "$(dirname "$0")/.."; root=$PWD; . "${STRIZH_SSH:?a file that defines K and H}"; cd "$root"
tar cf - -C tune-app src ui window build.rs Cargo.toml | ssh $K $H 'cd /d K:\win-lab\tune-app && (if exist src rmdir /s /q src) && (if exist window rmdir /s /q window) && tar xf -' || exit 1
for what in "$@"; do case $what in check) a='check --release';; test) a='test --release';; build) a='build --release';; lab) a='build --release --features lab --target-dir target-lab';; esac
  ssh $K $H "cd /d K:\\win-lab\\tune-app && build.cmd $a --color never -j 4" 2>&1 | grep -vE '^ *(Compiling|Checking|Download(ed|ing)|Adding|Removing|Locking|Updating) ' | tr -d '\r'; [ "${PIPESTATUS[0]}" = 0 ] || exit 1
done
