# Bakes the digits and letters of the clock into src/letters.rs. Font: Aileron (CC0), bundled with Pillow.
# Run: studio/.venv/bin/python app/art/letters.py
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

Z = 8 # drawn this much larger, then shrunk

def bake(chars, cap, stroke, narrow):
    size = 40
    while (b := ImageFont.load_default(size).getbbox('H'))[3] - b[1] < cap * Z - 2 * stroke: size += 2
    font = ImageFont.load_default(size); top = font.getbbox('H')[1] - stroke; over = 1
    data, table = [], []
    for ch in chars:
        im = Image.new('L', (160 * Z, 160 * Z)); ImageDraw.Draw(im).text((40 * Z, (40 + over) * Z - top), ch, 255, font=font, stroke_width=stroke)
        im = im.resize((round(160 * narrow), 160), Image.BOX).point(lambda v: 255 * (v > 127))
        box = im.getbbox(); x0, x1 = box[0], box[2]; rows = []
        for y in range(40, 40 + cap + 2 * over):
            on = [im.getpixel((x, y)) > 127 for x in range(x0, x1)] + [False]; runs, start = [], None
            for x, v in enumerate(on):
                if v and start is None: start = x
                if not v and start is not None: runs += [start, x - start]; start = None
            rows.append(runs)
        table.append((ch, x1 - x0, len(data))); y = 0
        while y < len(rows):
            n = 1
            while y + n < len(rows) and rows[y + n] == rows[y]: n += 1
            data += [n, len(rows[y]) // 2, *rows[y]]; y += n
    return cap + 2 * over, data, table

out = '// Generated (art/letters.py) from Aileron (CC0). Do not edit.\n\n/// Letters as rows: how many alike, how many bars, then each bar\'s start and width.\npub struct Letters {\n    pub height: i32,\n    pub gap: i32,\n    pub table: &\'static [(u8, u8, u16)],\n    pub rows: &\'static [u8],\n}\n'
for name, chars, cap, stroke, narrow, gap in (('BIG', '0123456789:', 52, 0, .8, 6), ('SMALL', '%0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ', 21, 2, .84, 3)):
    h, data, table = bake(chars, cap, stroke, narrow); print(name, len(data) + 4 * len(table), 'bytes')
    out += f"\npub static {name}: Letters = Letters {{\n    height: {h},\n    gap: {gap},\n    table: &[{', '.join(f'({ord(c)}, {w}, {at})' for c, w, at in table)}],\n    rows: &{data},\n}};\n"
# a running shoe, drawn here: the upper, then the sole
im = Image.new('L', (240, 160)); d = ImageDraw.Draw(im)
d.polygon([(8, 28), (40, 14), (58, 44), (92, 44), (112, 18), (150, 66), (206, 84), (228, 104), (228, 116), (8, 116)], 255)
d.rounded_rectangle((4, 128, 234, 150), 10, 255)
for x in (118, 138): d.line([(x, 62), (x + 18, 44)], 0, 7)
im = im.resize((42, 28), Image.LANCZOS); rows = []
for y in range(28):
    on = [im.getpixel((x, y)) > 127 for x in range(42)] + [False]; runs, start = [], None
    for x, v in enumerate(on):
        if v and start is None: start = x
        if not v and start is not None: runs += [start, x - start]; start = None
    rows.append(runs)
data, y = [], 0
while y < 28:
    n = 1
    while y + n < 28 and rows[y + n] == rows[y]: n += 1
    data += [n, len(rows[y]) // 2, *rows[y]]; y += n
print('SHOE', len(data), 'bytes')
out += f"\n/// The steps' picture, as the letter `s`.\npub static SHOE: Letters = Letters {{\n    height: 28,\n    gap: 0,\n    table: &[(115, 42, 0)],\n    rows: &{data},\n}};\n"
Path(__file__).parent.parent.joinpath('src/letters.rs').write_text(out)
