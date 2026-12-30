"""Real routes for the pretend phone (demo-phone.py): places from Nominatim, the way from OSRM and the streets from
Overpass, all on OpenStreetMap's data. Only the two places that were typed or clicked are sent there."""
import json, math, unicodedata, urllib.parse, urllib.request

AGENT = {'User-Agent': 'watch-simulator-demo/1.0'}
STREETS = 'motorway|trunk|primary|secondary|tertiary|residential|unclassified|living_street'
MAJOR = {'motorway', 'trunk', 'primary', 'secondary'}
TURN = {'left': 3, 'slight left': 2, 'sharp left': 4, 'right': 6, 'slight right': 5, 'sharp right': 7, 'uturn': 10}
KEEP = {'left': 8, 'slight left': 8, 'sharp left': 8, 'right': 9, 'slight right': 9, 'sharp right': 9}
FAR = 15_000  # streets along so much of the way, m


def get(url, data=None, wait=15):
    with urllib.request.urlopen(urllib.request.Request(url, data, AGENT), timeout=wait) as r:
        return json.load(r)


def find(text):
    """(name, lat, lon) of an address, or of "lat, lon"."""
    try:
        lat, lon = map(float, text.split(','))
        if abs(lat) <= 85 and abs(lon) <= 180:
            return 'Destination', lat, lon
    except ValueError:
        pass
    hit = get('https://nominatim.openstreetmap.org/search?' + urllib.parse.urlencode({'q': text, 'format': 'json', 'limit': 1, 'accept-language': 'en'}))
    if not hit:
        raise ValueError(f'No place found for "{text}". Try adding the city.')
    return hit[0]['display_name'].split(',')[0], float(hit[0]['lat']), float(hit[0]['lon'])


def plain(text):
    """Without accents: the simulator's watch font lacks some."""
    return unicodedata.normalize('NFKD', text).encode('ascii', 'ignore').decode().strip()


def thin(p, far):
    """Douglas-Peucker: the points without which the line would be off by more than `far` metres."""
    keep, todo = {0, len(p) - 1}, [(0, len(p) - 1)]
    while todo:
        a, b = todo.pop()
        (ax, ay), (bx, by) = p[a], p[b]
        dx, dy = bx - ax, by - ay
        long = dx * dx + dy * dy
        worst, at = far, None
        for i in range(a + 1, b):
            f = max(0, min(1, ((p[i][0] - ax) * dx + (p[i][1] - ay) * dy) / long)) if long else 0
            d = math.hypot(p[i][0] - ax - f * dx, p[i][1] - ay - f * dy)
            if d > worst:
                worst, at = d, i
        if at:
            keep.add(at)
            todo += [(a, at), (at, b)]
    return [p[i] for i in sorted(keep)]


class Real:
    """What demo-phone.py needs of a drive: `pts` in metres from the start, `along`, `turns` and the real pace."""

    def __init__(self, start, end, name):
        r = get(f'https://router.project-osrm.org/route/v1/driving/{start[1]},{start[0]};{end[1]},{end[0]}?steps=true&geometries=geojson&overview=false')
        if r.get('code') != 'Ok':
            raise ValueError('There is no way by car between these two.')
        way = r['routes'][0]
        steps = [s for leg in way['legs'] for s in leg['steps']]
        self.lon0, self.lat0 = steps[0]['geometry']['coordinates'][0]
        if way['distance'] < 50:
            raise ValueError('These two are too close to each other.')
        if way['distance'] > 1_000_000:
            raise ValueError('That is too far. Choose places less than 1000 km apart.')
        parts, far = [[self.xy(lon, lat) for lon, lat in s['geometry']['coordinates']] for s in steps], 2.0
        while sum(len(thin(p, far)) for p in parts) > 480 and far < 5000:
            far *= 1.5
        self.pts, self.turns = [], []
        for s, p in zip(steps, parts):
            m = s['maneuver']
            kind, side = m['type'], m.get('modifier', '')
            road = plain(s.get('name', '')) or plain(s.get('ref', '')) or 'the road ahead'
            code = 13 if kind == 'arrive' else 11 if kind in ('roundabout', 'rotary') else KEEP.get(side) if kind in ('fork', 'off ramp', 'merge') else None if kind in ('depart', 'exit roundabout', 'exit rotary', 'new name') else TURN.get(side)
            if code and self.pts:
                self.turns.append([len(self.pts) - 1, code, plain(name) or 'Destination' if code == 13 else road])
            for q in thin(p, far):
                if not self.pts or math.dist(self.pts[-1], q) > .5:
                    self.pts.append(q)
        if len(self.pts) > 512:
            raise ValueError('That way has too many turns for the watch. Choose places closer to each other.')
        self.turns[-1][0] = len(self.pts) - 1
        self.along = [0.0]
        for p, q in zip(self.pts, self.pts[1:]):
            self.along.append(self.along[-1] + math.dist(p, q))
        self.pace = max(3.0, way['distance'] / max(way['duration'], 1))
        self.roads = []

    def xy(self, lon, lat):
        return (lon - self.lon0) * 111_320 * math.cos(math.radians(self.lat0)), (lat - self.lat0) * 111_320

    def fetch_streets(self):
        near, last = [], -1e9
        for p, a in zip(self.pts, self.along):
            if a - last >= 150 and a < FAR:
                near.append(p)
                last = a
        k = 111_320 * math.cos(math.radians(self.lat0))
        spots = ','.join(f'{self.lat0 + y / 111_320:.5f},{self.lon0 + x / k:.5f}' for x, y in near + [self.pts[-1]] * (self.along[-1] < FAR))
        ask = f'[out:json][timeout:40];way[highway~"^({STREETS})$"](around:600,{spots});out tags geom;'
        for host in ('overpass-api.de', 'overpass.private.coffee'):
            try:
                got = get(f'https://{host}/api/interpreter', urllib.parse.urlencode({'data': ask}).encode(), 45)
                break
            except OSError:
                got = {'elements': []}
        self.roads = [(e['tags']['highway'] in MAJOR, thin([self.xy(g['lon'], g['lat']) for g in e['geometry']], 5)) for e in got['elements'] if len(e.get('geometry', [])) > 1]
        return len(self.roads)

    def around(self, x, y):
        """The streets near a spot as the watch takes them: nearest first, whole lines of at most 30 points."""
        out, n, near = [], 0, []
        for major, p in self.roads:
            run = []
            for i, q in enumerate(p):
                if any(abs(a - x) < 800 and abs(b - y) < 800 for a, b in p[max(0, i - 1):i + 2]):
                    run.append(q)
                    if i + 1 < len(p):
                        continue
                if len(run) > 1:
                    near.append((min(math.dist(a, (x, y)) for a in run), major, run))
                run = []
        for _, major, run in sorted(near, key=lambda r: r[0]):
            for i in range(0, len(run) - 1, 29):
                part = [q for q in run[i:i + 30] if abs(q[0] - x) < 32000 and abs(q[1] - y) < 32000]
                if len(part) > 1 and len(out) < 230 and n + len(part) <= 1150:
                    out.append((major, part))
                    n += len(part)
        return out
