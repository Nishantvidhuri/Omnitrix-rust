"""Draws the pictures of the water and medicine reminders, a glass and a capsule with a tablet, and packs them (water.py).
usage: studio/.venv/bin/python studio/reminders.py"""
import subprocess, sys, tempfile
from pathlib import Path
from PIL import Image, ImageDraw
here, N = Path(__file__).parent, 932
GREEN, BLACK = (28, 192, 82), (0, 0, 0)

def base():
    im = Image.new('RGB', (N, N)); d = ImageDraw.Draw(im); d.polygon([(N / 2, 0), (N, N / 2), (N / 2, N), (0, N / 2)], fill=GREEN)
    return im, d

def glass():
    im, d = base()
    d.polygon([(326, 250), (606, 250), (562, 690), (370, 690)], fill=BLACK)
    d.polygon([(352, 274), (580, 274), (572, 356), (360, 356)], fill=GREEN)  # the empty part
    d.polygon([(388, 400), (412, 400), (430, 640), (412, 640)], fill=GREEN)  # light on the side
    return im

def pills():
    im, d = base()
    pill = Image.new('L', (N, N)); p = ImageDraw.Draw(pill)
    p.rounded_rectangle((250, 380, 610, 520), 70, fill=255); p.rectangle((424, 380, 436, 520), fill=0); p.rounded_rectangle((460, 404, 570, 420), 8, fill=0)
    im.paste(BLACK, mask=pill.rotate(40, center=(430, 450)))
    d.ellipse((500, 520, 640, 660), fill=BLACK); d.line((530, 632, 612, 548), fill=GREEN, width=12)
    return im

with tempfile.TemporaryDirectory() as t:
    for name, im in (('water', glass()), ('med', pills())):
        png = Path(t) / f'{name}.png'; im.save(png)
        out = here.parent / f'app/src/{name}_art.rs'
        subprocess.run([sys.executable, here / 'water.py', png, out], check=True); Path(f'{out}.png').unlink()
