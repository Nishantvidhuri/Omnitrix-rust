"""Packs Humungousaur's drawing, joined from his GIF's frames (grey, twice as fine as the GIF), for app/src/chill.rs.
usage: titan.py DRAWING.png OUT.json"""
import sys, json
sys.argv, args = sys.argv[:1], sys.argv[1:]
from PIL import Image, ImageFilter, ImageChops
import importlib.util, os
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0]
ice = {}; exec(src, ice)
W, H = 288, 332
X0, Y0, X1 = 70, 48, 748                 # the drawing in the picture
K = (X1 - X0) / W
im = Image.open(args[0]).convert('L')
q = im.transform((W, H), Image.EXTENT, (X0, Y0, X1, Y0 + H * K), Image.BICUBIC); px = q.load()
near = q.filter(ImageFilter.MaxFilter(7)).load(); far = q.filter(ImageFilter.GaussianBlur(6)).load()
m = [[int(px[x, y] > max(23, near[x, y] * .5)) for x in range(W)] for y in range(H)]
ice['clean'](m, W, H, 9); c = ice['Coder'](); ice['code'](c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
json.dump({'body': list(body)}, open(args[1], 'w'), separators=(',', ':')); print('drawing', len(body), 'bytes', K, 'middle x', (400 - X0) / K, 'y', (340 - Y0) / K)
b = Image.new('L', (W, H)); b.putdata([v * 255 for r in m for v in r]); b.resize((W * 3, H * 3), Image.BILINEAR).save(args[1] + '.png')
