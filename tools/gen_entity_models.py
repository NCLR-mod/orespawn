#!/usr/bin/env python3
"""Bake assets/orespawn/geo.bin Bedrock geos into the client's baked Part rows.

The game's entity renderer hook draws live mobs with the original Geo models;
a mob spawner's preview does not call mod entity renderers, so it falls back to
the template species' vanilla armadillo model. Content entity types with a
`model` row plus `horizon_entity_model/*.json` are drawn with their own baked
Part table (including in spawners). This converts the same geo.bin the live
renderer uses, keeping the same Bedrock->Minecraft transform.
"""
import json, math, os, re, struct, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, 'assets/orespawn/geo.bin')
MOBS_RS = os.path.join(ROOT, 'src/mobs_data.rs')
OUT_DIR = os.path.join(ROOT, 'data/orespawn/horizon_entity_model')
ET_DIR = os.path.join(ROOT, 'data/orespawn/horizon/entity_type')

CORNERS = [
    [[0,0,1],[0,0,0],[1,0,0],[1,0,1]],          # down
    [[0,1,0],[0,1,1],[1,1,1],[1,1,0]],          # up
    [[1,1,0],[1,0,0],[0,0,0],[0,1,0]],          # north
    [[0,1,1],[0,0,1],[1,0,1],[1,1,1]],          # south
    [[0,1,0],[0,0,0],[0,0,1],[0,1,1]],          # west
    [[1,1,1],[1,0,1],[1,0,0],[1,1,0]],          # east
]

class Cur:
    def __init__(self, b):
        self.b = b; self.p = 0
    def take(self, n):
        s = self.b[self.p:self.p+n]; self.p += n; return s
    def u8(self): return self.take(1)[0]
    def u16(self): return struct.unpack('<H', self.take(2))[0]
    def i16(self): return struct.unpack('<h', self.take(2))[0]
    def f32(self): return struct.unpack('<f', self.take(4))[0]
    def v3(self): return [self.f32(), self.f32(), self.f32()]
    def s(self): return self.take(self.u8()).decode('utf-8')

def parse_geo_bin(src):
    c = Cur(src)
    assert c.take(4) == b'OSG2', 'bad geo.bin magic'
    n = c.u16()
    models = {}
    for _ in range(n):
        name = c.s()
        tw = c.u16(); th = c.u16()
        nb = c.u16()
        bones = []
        for _ in range(nb):
            bname = c.s(); parent = c.i16(); pivot = c.v3(); rot = c.v3()
            cubes = []
            for _ in range(c.u16()):
                o = c.v3(); s = c.v3(); inflate = c.f32()
                cpivot = c.v3(); crot = c.v3(); mirror = c.u8()
                faces = []
                for _ in range(6):
                    u = [c.f32(), c.f32(), c.f32(), c.f32()]
                    flip = c.u8()
                    faces.append((u, flip))
                cubes.append(dict(o=o, s=s, inflate=inflate, pivot=cpivot, rot=crot, mirror=mirror, faces=faces))
            bones.append(dict(name=bname, parent=parent, pivot=pivot, rot=rot, cubes=cubes))
        for _ in range(c.u16()):  # animations are not used by the static baked rest pose
            c.s(); c.f32(); c.u8()
            for _ in range(c.u16()):
                c.s()
                for _ in range(c.u8()):
                    c.u8()
                    for _ in range(c.u16()):
                        c.f32(); c.v3()
        models[name] = dict(tw=tw, th=th, bones=bones)
    assert c.p == len(src), (c.p, len(src))
    return models

def mat_mul(a, b):
    return [[sum(a[i][k]*b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def rot_x(a):
    c, s = math.cos(a), math.sin(a)
    return [[1,0,0],[0,c,-s],[0,s,c]]
def rot_y(a):
    c, s = math.cos(a), math.sin(a)
    return [[c,0,s],[0,1,0],[-s,0,c]]
def rot_z(a):
    c, s = math.cos(a), math.sin(a)
    return [[c,-s,0],[s,c,0],[0,0,1]]
def transform(m, p):
    return [sum(m[i][k]*p[k] for k in range(3)) for i in range(3)]
def cross(a, b):
    return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
def norm(v):
    l = math.sqrt(sum(x*x for x in v))
    return [x/l for x in v] if l > 1e-12 else [0.0, 0.0, 0.0]
def rnd(v): return [round(float(x), 5) for x in v]

def cube_rot(rot):
    rx, ry, rz = [math.radians(a) for a in rot]
    return mat_mul(mat_mul(rot_z(rz), rot_y(-ry)), rot_x(-rx))

def bake_bone(bone, bones):
    pivot = bone['pivot']
    parent = bone['parent']
    pp = bones[parent]['pivot'] if parent >= 0 and parent < len(bones) else [0.0, 0.0, 0.0]
    pose = [
        round(-(pivot[0] - pp[0]), 5),
        round((pivot[1] - pp[1]), 5),
        round((pivot[2] - pp[2]), 5),
        round(math.radians(-bone['rot'][0]), 7),
        round(math.radians(-bone['rot'][1]), 7),
        round(math.radians(bone['rot'][2]), 7),
        1.0, 1.0, 1.0,
    ]
    polygons, normals = [], []
    for cube in bone['cubes']:
        o, s = cube['o'], cube['s']
        inf = cube['inflate']
        x0 = -(o[0] + s[0]) + pivot[0] - inf
        x1 = -o[0] + pivot[0] + inf
        y0 = o[1] - pivot[1] - inf
        y1 = o[1] + s[1] - pivot[1] + inf
        z0 = o[2] - pivot[2] - inf
        z1 = o[2] + s[2] - pivot[2] + inf
        has_rot = any(abs(a) > 1e-4 for a in cube['rot'])
        cp = [-cube['pivot'][0] + pivot[0], cube['pivot'][1] - pivot[1], cube['pivot'][2] - pivot[2]]
        r = cube_rot(cube['rot']) if has_rot else None
        for fi in range(6):
            uv, flip = cube['faces'][fi]
            u0, v0, u1, v1 = uv
            if flip & 1: u0, u1 = u1, u0
            if flip & 2: v0, v1 = v1, v0
            if cube['mirror']: u0, u1 = u1, u0
            cvu = [(u0, v0), (u0, v1), (u1, v1), (u1, v0)]
            verts = []
            for k, unit in enumerate(CORNERS[fi]):
                p = [
                    x1 if unit[0] > 0.5 else x0,
                    y1 if unit[1] > 0.5 else y0,
                    z1 if unit[2] > 0.5 else z0,
                ]
                if r is not None:
                    q = [p[i] - cp[i] for i in range(3)]
                    q = transform(r, q)
                    p = [q[i] + cp[i] for i in range(3)]
                u, v = cvu[k]
                verts.append([round(p[0], 5), round(p[1], 5), round(p[2], 5), round(u, 6), round(v, 6)])
            n = norm(cross([verts[1][i]-verts[0][i] for i in range(3)],
                          [verts[2][i]-verts[0][i] for i in range(3)]))
            polygons.append(verts)
            normals.append(rnd(n))
    children = {}
    for idx, b in enumerate(bones):
        if b['parent'] == bones.index(bone):
            children[b['name']] = bake_bone(b, bones)
    return {'pose': pose, 'polygons': polygons, 'normals': normals, 'children': children}

def bake_model(model, scale):
    bones = model['bones']
    root = {'pose': [0, 0, 0, 0, 0, 0, scale, scale, scale],
            'polygons': [], 'normals': [], 'children': {}}
    for idx, b in enumerate(bones):
        if b['parent'] < 0:
            root['children'][b['name']] = bake_bone(b, bones)
    return root

def model_base(name):
    base = name
    if base.endswith('.geo.json'):
        base = base[:-len('.geo.json')]
    return base

def parse_mobs():
    text = open(MOBS_RS, encoding='utf-8').read()
    rows = re.findall(
        r'\{\s*name:\s*"([^"]+)",\s*model:\s*"([^"]+)",\s*texture:\s*"([^"]+)",\s*scale:\s*([\d.]+)',
        text)
    if not rows:
        raise SystemExit('no MOBS rows parsed')
    return [dict(name=n, model=m, texture=t, scale=float(sc)) for n, m, t, sc in rows]

def main():
    models = parse_geo_bin(open(BIN, 'rb').read())
    mobs = parse_mobs()
    by_base = {}
    for name, model in models.items():
        by_base[model_base(name)] = model
    shared = {}
    for m in mobs:
        base = model_base(m['model'])
        if base not in by_base:
            raise SystemExit(f'geo model missing for {m["name"]}: {m["model"]}')
        if base not in shared:
            shared[base] = m['scale']
    os.makedirs(OUT_DIR, exist_ok=True)
    for old in os.listdir(OUT_DIR):
        if old.endswith('.json'):
            os.remove(os.path.join(OUT_DIR, old))
    rows = {}
    for base, scale in sorted(shared.items()):
        part = bake_model(by_base[base], scale)
        key = f'orespawn:{base}#main'
        rows[key] = part
        doc = {key: part}
        with open(os.path.join(OUT_DIR, base + '.json'), 'w', encoding='utf-8') as f:
            json.dump(doc, f, separators=(',', ':'), ensure_ascii=False)
    # Point each entity type at its baked body and original texture.
    for m in mobs:
        path = os.path.join(ET_DIR, m['name'] + '.json')
        doc = json.load(open(path, encoding='utf-8'))
        doc['model'] = f'orespawn:{model_base(m["model"])}#main'
        doc['texture'] = m['texture']
        with open(path, 'w', encoding='utf-8') as f:
            json.dump(doc, f, ensure_ascii=False, indent=2)
            f.write('\n')
    print(f'baked {len(rows)} models for {len(mobs)} entity types into {OUT_DIR}')

if __name__ == '__main__':
    main()
