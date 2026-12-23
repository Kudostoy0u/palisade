#!/bin/bash
# Contact sheet of named shots, 2 columns, 800 px each:  sheet.sh out.png a b c ...
P="$(cd "$(dirname "$0")/../../.." && pwd)"; O="$1"; shift; python3 - "$P/shots/pal_app" "$O" "$@" <<'P'
import sys
from PIL import Image
d,o,*n=sys.argv[1:]; W,H=800,500; im=Image.new("RGB",(W*2,H*((len(n)+1)//2)))
for i,x in enumerate(n): im.paste(Image.open(f"{d}/{x}.png").convert("RGB").resize((W,H),Image.LANCZOS),(i%2*W,i//2*H))
im.save(o)
P
