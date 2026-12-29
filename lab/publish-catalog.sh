#!/bin/bash
# Builds the list of ~/projects/strizh-catalog, shows what changes, signs it here and copies it into the build of «Каталог». Then commit and push there.
# build.py lies in a public repository, so it never sees the key. Read the difference before answering.
set -e; me=$(cd "$(dirname "$0")" && pwd); cd "${1:-$HOME/projects/strizh-catalog}"; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
git log --oneline @{u}.. ; git diff --stat @{u}
env -i PATH="$PATH" python3 -I build.py "$t"
diff -u list/catalog.json "$t/catalog.json" || true
if [ -z "$YES" ]; then read -rp 'Sign this? [y/N] ' a; [ "$a" = y ] || exit 1; fi
cp "$t/catalog.json" list/; python3 -I "$me/sign.py" list/catalog.json; chmod 644 list/*; cp list/catalog.json "$me/../tune-app/ui/catalog.json"
# Icons come with the build, so that the first look needs no internet.
i="$me/../setup/catalog"; rm -rf "$i"; mkdir -p "$i"; python3 -I -c 'import json; [print(p["icon"]) for p in json.load(open("list/catalog.json"))["packages"]]' | sort -u | while read -r n; do cp "media/$n.webp" "$i/"; done
