"""Turns the ice GIF into the small pictures the watch unpacks (app/src/chill.rs): a quarter of the ring, frame by frame, then Big Chill.
usage: ice.py FILE.gif OUT.json"""
import sys, json
from PIL import Image
CX, CY, R = 319.0, 181.0, 169.0   # the ring in the GIF
N, W, H = 233, 112, 246           # the quarter, and the alien, in the watch's pixels
USE = [2, 4, 5, 6, 7, 8, 9, 10, 12, 17]

class Coder:
    def __init__(s): s.p = [1024] * 4096; s.low = 0; s.r = 0xFFFFFFFF; s.c = 0; s.n = 1; s.o = bytearray()
    def shift(s):
        if s.low < 0xFF000000 or s.low >= 1 << 32:
            k = s.low >> 32
            while s.n: s.o.append((s.c + k) & 255); s.c = 255; s.n -= 1
            s.c = s.low >> 24 & 255
        s.n += 1; s.low = (s.low & 0xFFFFFF) << 8
    def bit(s, c, b):
        m = (s.r >> 11) * s.p[c]
        if b: s.low += m; s.r -= m; s.p[c] -= s.p[c] >> 4
        else: s.r = m; s.p[c] += (2048 - s.p[c]) >> 4
        while s.r < 1 << 24: s.r = s.r << 8 & 0xFFFFFFFF; s.shift()
    def end(s):
        for _ in range(5): s.shift()
        return bytes(s.o[1:]).rstrip(b'\0')

def code(c, new, old, w, h):
    g = lambda m, x, y: m[y][x] if 0 <= x < w and 0 <= y < h else 0
    for y in range(h):
        for x in range(w):
            k = 0
            for dx, dy in ((-1,0),(-2,0),(-3,0),(-2,-1),(-1,-1),(0,-1),(1,-1),(2,-1),(-1,-2),(0,-2),(1,-2)): k = k << 1 | g(new, x + dx, y + dy)
            c.bit(k << 1 | g(old, x, y), new[y][x])

def clean(m, w, h, least):
    seen = set()
    for v in (1, 0):  # specks of light, then of dark
        for y in range(h):
            for x in range(w):
                if m[y][x] != v or (v, x, y) in seen: continue
                part, todo = [], [(x, y)]; seen.add((v, x, y))
                while todo:
                    a, b = todo.pop(); part.append((a, b))
                    for p, q in ((a+1,b),(a-1,b),(a,b+1),(a,b-1)):
                        if 0 <= p < w and 0 <= q < h and m[q][p] == v and (v, p, q) not in seen: seen.add((v, p, q)); todo.append((p, q))
                if len(part) < least:
                    for a, b in part: m[b][a] = 1 - v

def main(src, out):
    im = Image.open(src); fr = []
    for i in range(im.n_frames): im.seek(i); fr.append(im.convert('RGB').split()[1])
    c, old, light, sizes = Coder(), [[0] * N for _ in range(N)], [], []
    for i in USE:
        q = fr[i].transform((N, N), Image.EXTENT, (CX - R, CY - R, CX, CY), Image.BICUBIC); px = q.load(); top = sorted(q.tobytes())[-400]
        cut = max(20, top * .55); m = [[int(px[x, y] > cut and (232.5 - x) ** 2 + (232.5 - y) ** 2 < 233 ** 2) for x in range(N)] for y in range(N)]
        clean(m, N, N, 14); code(c, m, old, N, N); old = m; light.append(min(32, max(5, round(top * 32 / 185)))); sizes.append(len(c.o))
    ring = c.end(); k = R / 233
    q = fr[29].transform((W, H), Image.EXTENT, (CX - W / 2 * k, CY - H / 2 * k, CX + W / 2 * k, CY + H / 2 * k), Image.BICUBIC); px = q.load()
    def near(x, y): v = [px[a, b] for b in range(max(0, y - 9), min(H, y + 10), 3) for a in range(max(0, x - 9), min(W, x + 10), 3)]; return max(70, max(v) * .62)
    m = [[int(px[x, y] > near(x, y) and (x - W/2) ** 2 / 54 ** 2 + (y - H/2) ** 2 / 124 ** 2 < 1) for x in range(W)] for y in range(H)]
    clean(m, W, H, 9); c = Coder(); code(c, m, [[0] * W for _ in range(H)], W, H); body = c.end()
    json.dump({'use': USE, 'light': light, 'ring': list(ring), 'body': list(body)}, open(out, 'w'), separators=(',', ':'))
    print('ring', len(ring), sizes, 'body', len(body), light)
    s = Image.new('L', (N * 2 + W * 2, 492)); a = Image.new('L', (N, N)); a.putdata([v * 255 for r in old for v in r])
    s.paste(a, (0, 0)); s.paste(a.transpose(0), (N, 0)); s.paste(s.crop((0, 0, 2 * N, N)).transpose(1), (0, N))
    b = Image.new('L', (W, H)); b.putdata([v * 255 for r in m for v in r]); s.paste(b.resize((W * 2, 492), 0), (2 * N, 0)); s.save(out + '.png')
main(*sys.argv[1:3])
