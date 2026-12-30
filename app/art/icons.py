# Packs the dial's icons (art/icons.png, from tabler.mjs) into src/icons.rs: 64 x 64, drawn half as large.
# Tabler Icons, (c) Pawel Kuna, MIT licence. Run: studio/.venv/bin/python app/art/icons.py [preview.png] [new sheet of 512 x 512 icons]
import sys
from pathlib import Path
from PIL import Image
here, W = Path(__file__).parent, 64
if len(sys.argv) > 2:
    a = Image.open(sys.argv[2]).convert('L')
    a.resize((a.width * W // a.height, W), Image.BOX).point(lambda v: 255 * (v > 127)).convert('1').save(here / 'icons.png')
sheet = Image.open(here / 'icons.png').convert('L'); n = sheet.width // W; H = n * W; p = sheet.load()
ice = {}; exec((here.parent.parent / 'studio/ice.py').read_text().rsplit('\nmain(', 1)[0], ice)
rows = [[int(p[i * W + x, y] > 0) for x in range(W)] for i in range(n) for y in range(W)]
c = ice['Coder'](); ice['code'](c, rows, [[0] * W for _ in range(H)], W, H); data = list(c.end())
if len(sys.argv) > 1: sheet.save(sys.argv[1])
here.parent.parent.joinpath('studio/icons.bin').write_bytes(bytes(data))  # emit.mjs puts it into the shapes file
here.parent.joinpath('src/icons.rs').write_text(f'// Generated (art/icons.py). Do not edit. Tabler Icons, (c) Pawel Kuna, MIT licence.\n\n/// The dial\'s icons below each other, {W} x {W} each and drawn half as large; packed for chill.rs, in the shapes file (ICONS_ART in clips.rs).\npub const WIDE: usize = {W};\npub const HIGH: usize = {H};\n')
print(n, 'icons', len(data), 'bytes')
