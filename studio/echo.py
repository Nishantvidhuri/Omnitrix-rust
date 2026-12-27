"""Packs Echo Echo's drawing, the first picture of his GIF, for app/src/chill.rs.
usage: echo.py FILE.gif OUT.json"""
import sys, json, os
from PIL import Image, ImageFilter
ice = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0], ice)
W, H, K = 144, 220, 1.3626
im = Image.open(sys.argv[1]); im.seek(0); g = im.convert('RGB').split()[1]
b = g.crop((200, 60, 440, 300)).point(lambda v: 255 * (v > 60)).getbbox(); b = (b[0] + 200, b[1] + 60, b[2] + 200, b[3] + 60)
cx, cy = (b[0] + b[2]) / 2, (b[1] + b[3]) / 2; w, h = W / K / 2, H / K / 2
q = g.transform((W, H), Image.EXTENT, (cx - w, cy - h, cx + w, cy + h), Image.BICUBIC); px = q.load(); near = q.filter(ImageFilter.MaxFilter(7)).load()
m = [[int(px[x, y] > max(48, near[x, y] * .55)) for x in range(W)] for y in range(H)]
ice['clean'](m, W, H, 7); c = ice['Coder'](); ice['code'](c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
json.dump({'body': list(body)}, open(sys.argv[2], 'w'), separators=(',', ':')); print('box', b, 'middle', cx, cy, 'bytes', len(body))
o = Image.new('L', (W, H)); o.putdata([v * 255 for r in m for v in r]); o.resize((W * 4, H * 4), 0).save(sys.argv[2] + '.png')
