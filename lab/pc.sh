#!/bin/bash
# The Windows PC with the virtual machines, from here. PC=user@address KEY=file; pictures go to $OUT.
#   pc.sh run <seconds> <file.ps1>   pc.sh see [vm]   pc.sh hand <hand.ps1 arguments>   pc.sh questions [vm]
[ -f "$HOME/.config/strizh-lab" ] && . "$HOME/.config/strizh-lab"
: "${PC:?user@address of the Windows PC, for example in ~/.config/strizh-lab}" "${KEY:=$HOME/.ssh/id_ed25519}" "${OUT:=/tmp}"
go() { ssh -i "$KEY" -o ConnectTimeout=10 -o ServerAliveInterval=20 "$PC" "$@"; }
see() {
  timeout 40 ssh -i "$KEY" -o ConnectTimeout=10 "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File K:\\win-lab\\lab\\shot.ps1 -Name ${1:-wl-offline}" 2>/dev/null
  scp -q -i "$KEY" "$PC:K:/win-lab/${1:-wl-offline}.raw" "$OUT/see.raw" && python3 -c "
from PIL import Image
Image.frombytes('RGB',(1024,768),open('$OUT/see.raw','rb').read()[-1024*768*2:],'raw','BGR;16').save('$OUT/see.png')"
}
case $1 in
  run) timeout "$2" ssh -i "$KEY" -o ConnectTimeout=10 "$PC" "powershell -NoProfile -EncodedCommand $(iconv -t UTF-16LE "$3" | base64 -w0)" 2>/dev/null ;;
  see) see "$2" ;;
  hand) shift; go "powershell -NoProfile -ExecutionPolicy Bypass -File K:\\win-lab\\lab\\hand.ps1 $*" 2>/dev/null; sleep "${W:-6}"; see ;;
  # Until the light questions of the first start are on the screen.
  questions) for _ in $(seq 1 170); do see "$2" >/dev/null 2>&1; python3 -c "
from PIL import Image
import sys; p=list(Image.open('$OUT/see.png').resize((64,48)).get_flattened_data()); sys.exit(0 if sum(min(x)>150 for x in p)/len(p)>.5 else 1)" && { echo questions; exit; }; sleep 18; done; echo 'no questions' ;;
esac
