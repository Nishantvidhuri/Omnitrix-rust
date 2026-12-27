"""Packs the filled drawings of Chromastone, Brainstorm, Goop and Spidermonkey, one picture of their GIFs, for app/src/chill.rs.
usage: solid.py chroma|brain|goop|monkey FILE.gif OUT.json"""
import sys, json, os
from PIL import Image, ImageFilter
ice = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0], ice)
#        picture, ring's middle, his reach, box in the GIF, width of the drawing, darkest that counts, share of what is around
KIND = {'chroma': (29, (320, 179), 135, (187, 50, 453, 312), 272, 70, .74),
        'brain': (13, (314.5, 182), 131, (186, 106, 442, 304), 288, 45, .66),
        'goop': (0, (318, 180), 146, (168, 30, 468, 330), 288, 90, .5),
        'monkey': (0, (318, 179), 121, (204, 64, 432, 296), 288, 90, .5)}
at, (CX, CY), R, (a, b, c_, d), W, LOW, SHARE = KIND[sys.argv[1]]
K = W / (c_ - a); H = round((d - b) * K)
im = Image.open(sys.argv[2]); im.seek(at); g = im.convert('RGB').split()[1]
near = g.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(2))
box = lambda i: i.transform((W, H), Image.EXTENT, (a, b, c_, d), Image.BICUBIC).load()
p, q = box(g), box(near)
inside = lambda x, y: ((x + .5) / K + a - CX) ** 2 + ((y + .5) / K + b - CY) ** 2 < R * R
m = [[int(inside(x, y) and p[x, y] > max(LOW, q[x, y] * SHARE)) for x in range(W)] for y in range(H)]
ice['clean'](m, W, H, 12)
hole = [[1 - v for v in r] for r in m]; ice['clean'](hole, W, H, 7); m = [[1 - v for v in r] for r in hole]
c = ice['Coder'](); ice['code'](c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
json.dump({'body': list(body)}, open(sys.argv[3], 'w'), separators=(',', ':')); print(sys.argv[1], 'bytes', len(body), W, H, 'middle', (CX - a) * K, (CY - b) * K, 'per GIF pixel', K)
o = Image.new('L', (W, H)); o.putdata([v * 255 for r in m for v in r]); o.resize((W * 3, H * 3), 0).save(sys.argv[3] + '.png')
