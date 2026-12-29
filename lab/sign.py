#!/usr/bin/env python3
"""Signs a file: sign.py FILE [--reserve]. Writes FILE.sig (Ed25519 over the exact bytes, in hex).
~/.config/strizh-sign holds one command, which prints the key in PEM; {key} in it becomes "everyday" or "reserve".
Kept apart from the catalogue: nothing that others may change runs while the key is in memory."""
import pathlib, shlex, subprocess, sys
from cryptography.hazmat.primitives.serialization import load_pem_private_key

f = pathlib.Path(sys.argv[1]); command = shlex.split((pathlib.Path.home() / ".config/strizh-sign").read_text())
pem = subprocess.run([c.replace("{key}", "reserve" if "--reserve" in sys.argv else "everyday") for c in command], capture_output=True, check=True).stdout
pem = pem[pem.index(b"-----BEGIN"):]
f.with_name(f.name + ".sig").write_text(load_pem_private_key(pem, None).sign(f.read_bytes()).hex())
