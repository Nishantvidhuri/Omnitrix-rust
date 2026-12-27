"""Packs Alien X from his GIF for app/src/chill.rs: on the left his whole shape, on the right what is inside his outline.
usage: starman.py FILE.gif OUT.json"""
import sys, json, os
from PIL import Image, ImageFilter
ice = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0], ice)
CX, TOP, HALF, HIGH, K = 316, 50, 65, 262, 1.08
W1 = round(2 * HALF * K); H = round(HIGH * K); W = W1 * 2
im = Image.open(sys.argv[1]); im.seek(9)
g = im.convert('RGB').split()[1].transform((W1 * 2, H * 2), Image.EXTENT, (CX - HALF, TOP, CX + HALF, TOP + HIGH), Image.BICUBIC)
p = g.load()
def shrink(m):  # two by two, by majority
    return [[int(m[2*y][2*x] + m[2*y][2*x+1] + m[2*y+1][2*x] + m[2*y+1][2*x+1] >= 2) for x in range(W1)] for y in range(H)]
m = shrink([[int(p[x, y] > 22 and (x / 2 / K - HALF) ** 2 + (y / 2 / K + TOP - 179) ** 2 < 134 ** 2) for x in range(W1 * 2)] for y in range(H * 2)])
ice['clean'](m, W1, H, 60)
hole = [[1 - v for v in r] for r in m]; ice['clean'](hole, W1, H, 26); m = [[1 - v for v in r] for r in hole]
# the outside, reached from the edge, tells the outline from the lines on him
out = [[0] * W1 for _ in range(H)]; todo = [(x, y) for x in range(W1) for y in (0, H - 1)] + [(x, y) for y in range(H) for x in (0, W1 - 1)]
while todo:
    x, y = todo.pop()
    if 0 <= x < W1 and 0 <= y < H and not out[y][x] and not m[y][x]:
        out[y][x] = 1; todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
far = Image.new('L', (W1, H)); far.putdata([255 * v for r in out for v in r]); far = far.filter(ImageFilter.MaxFilter(7)).load()
inner = [[int(m[y][x] and not far[x, y]) for x in range(W1)] for y in range(H)]; ice['clean'](inner, W1, H, 8)
both = [m[y] + inner[y] for y in range(H)]
c = ice['Coder'](); ice['code'](c, both, [[0] * W for _ in range(H)], W, H); body = c.end()
json.dump({'body': list(body)}, open(sys.argv[2], 'w'), separators=(',', ':')); print('bytes', len(body), W, H, 'middle', HALF * K, (179 - TOP) * K)
o = Image.new('L', (W, H)); o.putdata([v * 255 for r in both for v in r]); o.resize((W * 3, H * 3), 0).save(sys.argv[2] + '.png')
