#!/usr/bin/env python3
"""A pretend phone for Vela Nav in the simulator: demo-phone.py PORT [SPEED m/s]. It sends a made-up drive through a
made-up town, in the messages of Vela Nav (NOTICE.md). HOME or WORK on the watch starts one; HOME starts by itself
after a while. Nothing of that is a real place: for those, http://127.0.0.1:4174 takes a start and a destination while
Vela Nav is open (real_drive.py). HOME then is that drive, until this program ends."""
import json, math, queue, select, socket, struct, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import real_drive

PORT, SPEED = int(sys.argv[1]), float(sys.argv[2]) if len(sys.argv) > 2 else 22.0
STEP, WAIT_S = 120, 8  # between two streets, m; until the drive starts by itself
PAGE = 4174
LEFT, RIGHT, ARRIVE = 3, 6, 13
# corners in streets from the start, and the road after each
HOME = [((0, 0), 'Hero Street'), ((0, 4), 'Crash Avenue'), ((3, 4), 'Galaxy Road'), ((3, 8), 'Echo Lane'), ((-2, 8), 'Comet Way'), ((-2, 11), 'Home')]
WORK = [((0, 0), 'Hero Street'), ((0, 3), 'Orbit Road'), ((-4, 3), 'Rocket Street'), ((-4, 7), 'Star Lane'), ((-1, 7), 'Work')]


def at(c, r):
    """Where column c crosses row r, in metres: a grid that is not quite straight."""
    x, y = c * STEP, r * STEP
    return x + 26 * math.sin(y / 210) - 26 * math.sin(0), y + 22 * math.sin(x / 170)


def line(a, b, n):
    return [at(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(n + 1)]


class Drive:
    pace, limit = 11, 50

    def __init__(self, stops):
        self.pts, self.turns = [at(*stops[0][0])], []
        for (a, _), (b, road) in zip(stops, stops[1:]):
            n = 4 * max(abs(a[0] - b[0]), abs(a[1] - b[1]))
            self.pts += line(a, b, n)[1:]
            self.turns.append([len(self.pts) - 1, road])
        self.along = [0.0]
        for p, q in zip(self.pts, self.pts[1:]):
            self.along.append(self.along[-1] + math.dist(p, q))
        for i, t in enumerate(self.turns):
            if i == len(self.turns) - 1:
                t.insert(1, ARRIVE)
            else:
                k = t[0]
                (ax, ay), (bx, by), (cx, cy) = self.pts[k - 1:k + 2]
                t.insert(1, LEFT if (bx - ax) * (cy - by) - (by - ay) * (cx - bx) > 0 else RIGHT)

    def around(self, x, y):
        c, r = round(x / STEP), round(y / STEP)
        lines = [(k % 4 == 0, line((k, r - 7), (k, r + 7), 14)) for k in range(c - 7, c + 8)]
        # some streets end, as they do in a town
        return lines + [(k % 4 == 0, line((c - 7 if k % 3 else c - 2, k), (c + 7 if k % 5 else c + 3, k), 14 if k % 3 and k % 5 else 9)) for k in range(r - 7, r + 8)]

    def place(self, m):
        m = min(m, self.along[-1])
        i = next(i for i, a in enumerate(self.along) if a >= m and i)
        (ax, ay), (bx, by) = self.pts[i - 1], self.pts[i]
        f = (m - self.along[i - 1]) / (self.along[i] - self.along[i - 1])
        return ax + (bx - ax) * f, ay + (by - ay) * f, math.atan2(bx - ax, by - ay), i


PHONE, ASKED = [None], queue.Queue()  # drives for the watch, from the page's threads; None: the streets have come


class Page(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def answer(self, body, kind='application/json'):
        self.send_response(200)
        self.send_header('Content-Type', kind)
        self.send_header('Referrer-Policy', 'strict-origin')
        self.end_headers()
        self.wfile.write(body if isinstance(body, bytes) else json.dumps(body).encode())

    def ours(self):
        here = f'127.0.0.1:{PAGE}'
        ok = self.headers.get('Host') == here and self.headers.get('Origin', f'http://{here}') == f'http://{here}'
        if not ok:
            self.send_error(403)
        return ok

    def do_GET(self):
        if not self.ours():
            return
        if self.path != '/car':
            return self.answer(Path(__file__).with_name('map-page.html').read_bytes(), 'text/html; charset=utf-8')
        p = PHONE[0]
        d = p.drive
        self.answer({'at': on_map(d, d.place(p.m)[:2]) if isinstance(d, real_drive.Real) else None})

    def do_POST(self):
        if not self.ours() or self.headers.get('Content-Type') != 'application/json':
            return
        try:
            q = json.loads(self.rfile.read(min(int(self.headers['Content-Length']), 5000)))
            a, b = real_drive.find(q['from']), real_drive.find(q['to'])
            d = Real(a[1:], b[1:], b[0])
            ASKED.put((d, max(4, d.pace * min(20, max(1, q['times'])))))
            threading.Thread(target=lambda: d.fetch_streets() and ASKED.put(None), daemon=True).start()
            self.answer({'name': b[0], 'm': d.along[-1], 'line': [on_map(d, p) for p in d.pts]})
        except ValueError as e:
            self.answer({'error': str(e)})
        except OSError:
            self.answer({'error': 'The map service did not answer. Check the internet and try again.'})


class Real(real_drive.Real):
    limit = 0  # not known: no sign
    place = Drive.place


def on_map(d, p):
    return d.lat0 + p[1] / 111_320, d.lon0 + p[0] / (111_320 * math.cos(math.radians(d.lat0)))


class Phone:
    def __init__(self, s):
        self.s, self.seq, self.set, self.drive, self.m, self.text, self.centre, self.start, self.route = s, 0, 0, None, 0.0, None, None, 0, 0
        self.speed, self.frame, self.home = SPEED, 0, None

    def send(self, kind, body):
        assert len(body) <= 124
        self.s.sendall((b'n1' + kind + bytes([self.seq]) + body).hex().encode() + b'\n')
        self.seq = (self.seq + 1) & 255
        time.sleep(.004)  # the watch takes them one by one

    def places(self):
        self.send(b'P', bytes([3, self.start]))

    def state(self, snap=0):
        flags = 32 | snap
        if not self.drive:
            return self.send(b'S', bytes([flags]) + bytes(23))
        d, end = self.drive, self.drive.along[-1]
        x, y, course, i = d.place(self.m)
        ahead = [t for t in d.turns if d.along[t[0]] > self.m] or d.turns[-1:]
        left = end - self.m
        k, turn, road = ahead[0]
        dist = max(0, round(d.along[k] - self.m))
        after, after_m = (ahead[1][1], round(d.along[ahead[1][0]] - d.along[k])) if len(ahead) > 1 else (0, 0)
        if road != self.text:
            self.text = road
            self.send(b'T', road.encode()[:100])
        flags |= 1 | 16 | (2 if left <= 0 else 0)
        self.send(b'S', struct.pack('<BBHBHHHBiiHH', flags, turn, min(dist, 65535), after, min(after_m, 65535), min(65535, round(left / 10)), min(65535, round(max(left, 0) / d.pace)), d.limit, round(x), round(y), int(course / math.tau * 65536) & 0xffff, i))

    def line(self):
        p, n = self.drive.pts, len(self.drive.pts)
        scale = int(max(abs(v) for q in p for v in q)) // 32767 + 1
        self.route = (self.route + 1) & 255
        self.send(b'B', struct.pack('<BHBH', self.route, n, scale, self.frame))
        for a in range(0, n, 30):
            part = p[a:a + 30]
            self.send(b'R', struct.pack('<BHB', self.route, a, len(part)) + b''.join(struct.pack('<hh', int(x / scale), int(y / scale)) for x, y in part))
        self.send(b'E', struct.pack('<BH', self.route, n))

    def streets(self, force=False):
        x, y, _, _ = self.drive.place(self.m)
        if not force and self.centre and math.dist(self.centre, (x, y)) < 250:
            return
        self.centre, self.set = (x, y), (self.set + 1) & 255
        ox, oy = round(x), round(y)
        lines = self.drive.around(x, y)
        self.send(b'G', struct.pack('<Bii', self.set, ox, oy))
        for major, p in lines:
            self.send(b'H', bytes([self.set, len(p), major]) + b''.join(struct.pack('<hh', round(a) - ox, round(b) - oy) for a, b in p))
        self.send(b'J', struct.pack('<BHH', self.set, len(lines), sum(len(p) for _, p in lines)))

    def everything(self):
        self.places()
        if self.drive:
            self.text = None
            self.line()
            self.streets(True)
        self.state(64)

    def begin(self, drive, speed=SPEED):
        self.drive, self.m, self.centre, self.speed, self.frame = drive, 0.0, None, speed, self.frame + 1
        self.everything()


def main():
    for _ in range(100):
        try:
            s = socket.create_connection(('127.0.0.1', PORT))
            break
        except OSError:
            time.sleep(.1)
    else:
        return
    p, opened, tick, rest, buf, seen = Phone(s), time.time(), time.time(), 0, b'', False
    PHONE[0] = p
    try:
        threading.Thread(target=ThreadingHTTPServer(('127.0.0.1', PAGE), Page).serve_forever, daemon=True).start()
    except OSError:
        pass  # another simulator has it
    while True:
        ready, _, _ = select.select([s], [], [], max(0, tick - time.time()))
        while not ASKED.empty():
            new = ASKED.get()
            if new:
                p.home, rest = new, 0
                p.begin(*new)
            elif p.drive:
                p.streets(True)
        if ready:
            got = s.recv(4096)
            if not got:
                return
            buf += got
            *msgs, buf = buf.split(b'\n')
            for m in msgs:
                m = bytes.fromhex(m.decode())
                if m == b'n1Q':
                    seen = True
                    p.everything()
                elif m[:3] == b'n1A' and not p.drive:
                    p.begin(*(p.home or [Drive(HOME)])) if m[3] == 1 else p.begin(Drive(WORK))
        if time.time() < tick:
            continue
        tick += 1
        if p.drive:
            if p.m >= p.drive.along[-1]:
                rest += 1
                if rest > 8:
                    p.drive, rest, opened = None, 0, time.time() + 1e9  # the next one only when it is asked for
            else:
                p.m = min(p.m + p.speed, p.drive.along[-1])
                p.streets()
        elif seen and time.time() - opened > WAIT_S:
            p.begin(Drive(HOME))
        p.state()


try:
    main()
except (BrokenPipeError, ConnectionError, KeyboardInterrupt):
    pass
