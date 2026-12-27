"""Packs Jetray's drawing, the last picture of his GIF, for app/src/chill.rs.
usage: jet.py FILE.gif OUT.json"""
import sys, json, os
from PIL import Image, ImageFilter
ice = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0], ice)
CX, CY, R = 320, 180, 129           # the ring's middle in the GIF; farther out are its marks
W, H, K = 288, 200, 288 / 266
X0, Y0 = 182, 90
BODY = [(38, 20), (200, 44), (155, 57), (165, 71)]     # where his parts start
im = Image.open(sys.argv[1]); im.seek(im.n_frames - 1); g = im.convert('RGB').split()[1]; p = g.load()
for y in range(g.height):
    for x in range(g.width):
        if (x - CX) ** 2 + (y - CY) ** 2 > R * R: p[x, y] = 0
q = g.transform((W, H), Image.EXTENT, (X0, Y0, X0 + W / K, Y0 + H / K), Image.BICUBIC); px = q.load()
m = [[int(px[x, y] > 88) for x in range(W)] for y in range(H)]
ice['clean'](m, W, H, 9)
# the speed lines go: the app draws moving ones
seen = [[0] * W for _ in range(H)]
for y in range(H):
    for x in range(W):
        if m[y][x] and not seen[y][x]:
            seen[y][x] = 1; part = [(x, y)]
            for a, b in part:
                for i in range(a - 1, a + 2):
                    for j in range(b - 1, b + 2):
                        if 0 <= i < W and 0 <= j < H and m[j][i] and not seen[j][i]: seen[j][i] = 1; part.append((i, j))
            xs, ys = [a for a, _ in part], [b for _, b in part]
            box = (min(xs), min(ys), max(xs), max(ys), len(part)); gone = box[:2] not in BODY
            if '-v' in sys.argv: print(box, 'gone' if gone else '')
            if gone:
                for a, b in part: m[b][a] = 0
BX, BY, W, H = 38, 20, 240, 157; m = [r[BX:BX + W] for r in m[BY:BY + H]]
c = ice['Coder'](); ice['code'](c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
json.dump({'body': list(body)}, open(sys.argv[2], 'w'), separators=(',', ':')); print('bytes', len(body), 'middle', (CX - X0) * K - BX, (CY - Y0) * K - BY, 'one pixel is', 233 / 170 / K, 'of the screen')
o = Image.new('L', (W, H)); o.putdata([v * 255 for r in m for v in r]); o.resize((W * 5, H * 5), 0).save(sys.argv[2] + '.png')
