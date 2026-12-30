"""Packs the picture of the water or medicine reminder (black drawing on a green square standing on its corner) for app/src/water_art.rs or med_art.rs.
The drawing itself goes to studio/water.bin or med.bin.
usage: water.py PICTURE OUT.rs"""
import sys, os
from PIL import Image
ice = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ice.py')).read().rsplit('\nmain(', 1)[0], ice)
im = Image.open(sys.argv[1]).convert('RGB').split()[1]; N = im.width; K = 466 / N; px = im.load()
dark = Image.new('L', im.size); dark.putdata([255 if px[x, y] < 110 and abs(x - N / 2) + abs(y - N / 2) < N / 2 - 14 else 0 for y in range(N) for x in range(N)])
a, b, c_, d = dark.getbbox(); w, H = round((c_ - a) * K), round((d - b) * K)
W = (w + 7) // 8 * 8  # whole bytes a row
p = dark.crop((a, b, c_, d)).resize((w, H), Image.LANCZOS).load()
m = [[int(x < w and p[x, y] > 140) for x in range(W)] for y in range(H)]
ice['clean'](m, W, H, 6)
hole = [[1 - v for v in r] for r in m]; ice['clean'](hole, W, H, 6); m = [[1 - v for v in r] for r in hole]
c = ice['Coder'](); ice['code'](c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), os.path.basename(sys.argv[2]).replace('_art.rs', '.bin')), 'wb').write(bytes(body))  # travels in the shapes file (emit.mjs)
open(sys.argv[2], 'w').write(f'''// Generated (studio/water.py) from an uploaded picture. Do not edit.
pub const W: i32 = {W};
pub const H: i32 = {H};
/// Where its left and upper edge are on the screen.
pub const AT: (i32, i32) = ({round(a * K)}, {round(b * K)});
''')
print('bytes', len(body), W, H, 'at', round(a * K), round(b * K))
o = Image.new('L', (W, H)); o.putdata([v * 255 for r in m for v in r]); o.resize((W * 3, H * 3), 0).save(sys.argv[2] + '.png')
