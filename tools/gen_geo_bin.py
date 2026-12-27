import os,re,json,struct,glob,math
ROOT='/home/user/Doubao/chats/38413045941504549/orespawn'
SRC='/tmp/casrc/crazynessawakened'
ASSET='/tmp/craziness/assets/craziness_awakened'
mobs=[os.path.basename(p)[:-5] for p in glob.glob(f'{ROOT}/data/orespawn/horizon/entity_type/*.json')]
reg=open(f'{SRC}/init/CrazinessAwakenedModEntityRenderers.java').read()
rpair=dict(re.findall(r'CrazinessAwakenedModEntities\.(\w+)\.get\(\),\s*(\w+)::new',reg))
def find_key(name):
    k=name.upper()
    if k in rpair: return k
    for x in rpair:
        if x.lower().replace('_','')==name.replace('_',''): return x
    return None
EXTRA={
 'rock':('rock_living.geo.json','stone2',1.0,16,16),
 'wither_rock':('rock_living.geo.json','weakness',1.0,16,16),
 'exploding_rock':('rock_living.geo.json','explode',1.0,16,16),
 'craziness_awakened_coin':('coin_living.geo.json','sdgdhdfh',0.5,16,16),
 'emperorscorpionface':('blank.geo.json','blank',1.0,16,16),
 'earthquake':('blank.geo.json','blank',1.0,16,16),
}
EXTRA_TEX={'laser':'laserpurple'}
cowtex={'apple_cow':'apple_cow_red','golden_apple_cow':'goldenapplecow','enchanted_golden_apple_cow':'egoldenapplecow','crystal_apple_cow':'swfvdc'}
hostile={
'alien','attack_squid','basilisc','bomb_bot','brown_ant','caterkiller','dimetrodon','dungeon_beast','emperor_scorpion','ent','ent_minion','hercules_beetle','jumpy_bug','large_worm','mad_duck','mantis','mobzilla','molenoid','mothra','nastysaurus','nightmare','rainbow_crab','rat','red_ant','rhyno_beetle','robo_gunner','robo_jeffery','robo_pounder','robo_sniper','rotator','scorpion','sea_monster','sea_viper','spit_bug','termite','terrible_terror','the_king','the_kraken','trex','triffid','unstable_ant','vortex','wasp','water_dragon','wtf','emperorscorpionface','earthquake'}
attrmap={'22276':'minecraft:max_health','22279':'minecraft:movement_speed','22277':'minecraft:follow_range','22281':'minecraft:attack_damage','22284':'minecraft:armor','22278':'minecraft:knockback_resistance','22282':'minecraft:attack_knockback','22280':'minecraft:flying_speed'}
stats={}
for name in mobs:
    fk=find_key(name); ent=''
    if fk:
        rn=rpair[fk]; rp=f'{SRC}/client/renderer/{rn}.java'
        rs=open(rp).read()
        m=re.search(r'GeoEntityRenderer<(\w+)>',rs)
        if m: ent=m.group(1)
    if not ent:
        cls=''.join(w.capitalize() for w in name.split('_'))+'Entity'
        if os.path.exists(f'{SRC}/entity/{cls}.java'): ent=cls
    sp=f'{SRC}/entity/{ent}.java'
    attrs={}
    if os.path.exists(sp):
        s=open(sp).read()
        am=re.search(r'createAttributes\(\) \{(.*?)\n    \}',s,re.S)
        if am:
            for srg,val in re.findall(r'Attributes\.f_(\d+)_\s*,\s*(-?[\d.]+)',am.group(1)):
                if srg in attrmap: attrs[attrmap[srg]]=float(val)
    stats[name]={'attrs':attrs,'hostile':name in hostile}
info={}
for name in mobs:
    if name in EXTRA:
        geo,tex,scale,tw,th=EXTRA[name]; anim=None
        tp=f'{ROOT}/assets/orespawn/textures/entity/{tex}.png'
        if not os.path.exists(tp): raise SystemExit(f'MISSING TEX {name} {tex}')
        info[name]={'geo':geo,'anim':None,'texture':tex,'scale':scale,'tw':tw,'th':th,'hostile':stats[name]['hostile'],'attrs':stats[name]['attrs']}
        continue
    if name in cowtex:
        geo='cow'; anim=None; tex=cowtex[name]; scale=1.0; tw=64; th=32
    else:
        fk=find_key(name); rn=rpair[fk]; rs=open(f'{SRC}/client/renderer/{rn}.java').read()
        ent=re.search(r'GeoEntityRenderer<(\w+)>',rs).group(1)
        model=re.search(r'new (\w+Model)\(\)',rs).group(1)
        ms=open(f'{SRC}/entity/model/{model}.java').read()
        geo=re.search(r'"(geo/[^"]+)"',ms).group(1); anim=re.search(r'"(animations/[^"]+)"',ms).group(1)
        es=open(f'{SRC}/entity/{ent}.java').read()
        mm=re.search(r'TEXTURE,\s*\(Object\)"([\w.]+)"',es)
        tex=EXTRA_TEX.get(name, mm.group(1) if mm else 'texture')
        sm=re.findall(r'scale(?:Height|Width)?\s*=\s*([0-9.]+)f',rs)
        scale=float(sm[0]) if sm else 1.0
        tw=th=0
    gp=f'{ASSET}/{geo}'
    if name not in cowtex:
        gd=json.load(open(gp))['minecraft:geometry'][0]['description']
        tw=gd['texture_width']; th=gd['texture_height']
    tp=f'{ROOT}/assets/orespawn/textures/entity/{tex}.png'
    if not os.path.exists(tp): raise SystemExit(f'MISSING TEX {name} {tex}')
    ap = f'{ASSET}/{anim}' if anim else None
    if ap and not os.path.exists(ap): raise SystemExit(f'MISSING ANIM {name} {anim}')
    info[name]={'geo':geo if geo=='cow' else geo.split('/')[-1], 'anim':anim.split('/')[-1] if anim else None, 'texture':tex, 'scale':scale, 'tw':tw, 'th':th, 'hostile':stats[name]['hostile'], 'attrs':stats[name]['attrs']}
geo_files=sorted({v['geo'] for v in info.values() if v['geo']!='cow'})
anim_of_geo={}
for name,v in info.items():
    if v['geo']!='cow': anim_of_geo[v['geo']]=v['anim']

def load_anim(path, model):
    if not path: return []
    d=json.load(open(path)); out=[]
    for an,av in d.get('animations',{}).items():
        length=float(av.get('animation_length') or 1.0)
        bones=[]
        for bn,bv in av.get('bones',{}).items():
            tracks=[]
            for kind_name,kind in [('rotation',0),('position',1),('scale',2)]:
                tr=bv.get(kind_name)
                if not tr: continue
                keys=[]
                if isinstance(tr,dict):
                    for kt,kv in tr.items():
                        if kt in ('pre','post'): continue
                        try: t=float(kt)
                        except: continue
                        vec=None
                        if isinstance(kv,dict):
                            if 'vector' in kv: vec=kv['vector']
                            elif 'pre' in kv or 'post' in kv:
                                q=kv.get('post',kv.get('pre')); vec=q.get('vector') if isinstance(q,dict) else q
                        elif isinstance(kv,(list,tuple)): vec=kv
                        if vec and len(vec)>=3:
                            try: keys.append((t,[float(vec[0]),float(vec[1]),float(vec[2])]))
                            except (TypeError, ValueError): pass
                keys.sort()
                if keys: tracks.append((kind,keys))
            if tracks: bones.append((bn,tracks))
        if bones: out.append((an,length,1 if av.get('loop',False) else 0,bones))
    return out

def clamp01(x): return max(0.0,min(1.0,x))
def norm_rect(r,tw,th):
    a,b,c,d=r
    x0=clamp01(a/tw); y0=clamp01(b/th); x1=clamp01(c/tw); y1=clamp01(d/th)
    return [min(x0,x1),min(y0,y1),max(x0,x1),max(y0,y1)]

def boxuv_faces(uv,w,h,d):
    # Bedrock boxUV as GeckoLib's BakedModelFactory lays it out (X mirrored):
    # west/east texture halves are swapped and the down face sits beside the top.
    u,v=uv
    return {
      'up':    (u+d, v, u+d+w, v+d),
      'down':  (u+d+w, v, u+d+w+w, v+d),
      'north': (u+d, v+d, u+d+w, v+d+h),
      'south': (u+d+w+d, v+d, u+d+w+d+w, v+d+h),
      'west':  (u+d+w, v+d, u+d+w+d, v+d+h),
      'east':  (u, v+d, u+d, v+d+h),
    }

def boxuv_faces_vanilla(uv,w,h,d):
    # Java vanilla CubeDefinition layout (no X mirror, west/east not swapped).
    u,v=uv
    return {
      'up':    (u+d, v, u+d+w, v+d),
      'down':  (u+d+w, v, u+d+w+w, v+d),
      'north': (u+d, v+d, u+d+w, v+d+h),
      'south': (u+d+w+d, v+d, u+d+w+d+w, v+d+h),
      'west':  (u, v+d, u+d, v+d+h),
      'east':  (u+d+w, v+d, u+d+w+d, v+d+h),
    }

def mk_cube(o,s,faces_px,tw,th,inflate=0.0,pivot=(0,0,0),rot=(0,0,0),mirror=0):
    faces=[]
    for k in ['down','up','north','south','west','east']:
        r,flip=faces_px[k]
        faces.append((norm_rect(r,tw,th),flip))
    return {'o':o,'s':s,'inflate':inflate,'pivot':list(pivot),'rot':list(rot),'mirror':mirror,'faces':faces}

def bounds_cube(b,tw,th,faces_px,inflate=0.0,pivot=(0,0,0),rot=(0,0,0),mirror=0):
    x0,x1,y0,y1,z0,z1=b
    o=[-x1,y0,z0]; s=[x1-x0,y1-y0,z1-z0]
    return mk_cube(o,s,faces_px,tw,th,inflate,pivot,rot,mirror)

# ---------- Vanilla CowModel (exact 1.20.1 geometry, y-up world frame) ----------
def cow_model():
    tw,th=64,32
    def fv(faces_px, flips=None):
        flips=flips or {}
        return {k:((faces_px[k][0], faces_px[k][1], faces_px[k][2], faces_px[k][3]), flips.get(k,0)) for k in ['down','up','north','south','west','east']}
    # body: raw box (12,18,10) at uv(18,4), rotated +90 deg about X (vanilla java space)
    f=boxuv_faces_vanilla((18,4),12,18,10)
    flips={k:(2 if k=='down' else 0) for k in f}
    body_faces={'down':f['north'],'up':f['south'],'north':f['up'],'south':f['down'],'west':f['west'],'east':f['east']}
    body=bounds_cube((-6,6,12,22,-8,10),tw,th,fv(body_faces))
    # udder: vanilla extra box (52,0) local (-2,2,-8) size (4,6,1), rotated with body
    uf=boxuv_faces_vanilla((52,0),4,6,1)
    udder_faces={'down':uf['north'],'up':uf['south'],'north':uf['up'],'south':uf['down'],'west':uf['west'],'east':uf['east']}
    udder=bounds_cube((-2,2,11,12,4,10),tw,th,fv(udder_faces))
    # head: raw (-4,-4,-6) size (8,8,6) at uv(0,0): world y 16..24, z -14..-8
    hf=boxuv_faces_vanilla((0,0),8,8,6)
    head=bounds_cube((-4,4,16,24,-14,-8),tw,th,fv(hf,{'down':2}))
    # horns: uv(22,0), size(1,3,1)
    horn_f=boxuv_faces_vanilla((22,0),1,3,1)
    horn_l=bounds_cube((-5,-4,22,25,-12,-11),tw,th,fv(horn_f,{'down':2}))
    horn_r=bounds_cube((4,5,22,25,-12,-11),tw,th,fv(horn_f,{'down':2}))
    # legs: uv(0,16), size(4,12,4)
    lf=boxuv_faces_vanilla((0,16),4,12,4)
    def leg(x,xp,z):
        return bounds_cube((x,x+4,0,12,z,z+4),tw,th,fv(lf,{'down':2}),
                           pivot=(-xp,12,z+2))
    leg0=leg(-6,-4,5)
    leg1=leg(2,4,5)
    leg2=leg(-6,-4,-8)
    leg3=leg(2,4,-8)
    bones=[
      {'name':'body','parent':-1,'pivot':[0,0,0],'rot':[0,0,0],'cubes':[body,udder]},
      {'name':'head','parent':-1,'pivot':[0,20,-8],'rot':[0,0,0],'cubes':[head,horn_l,horn_r]},
      {'name':'leg0','parent':-1,'pivot':[4,12,7],'rot':[0,0,0],'cubes':[leg0]},
      {'name':'leg1','parent':-1,'pivot':[-4,12,7],'rot':[0,0,0],'cubes':[leg1]},
      {'name':'leg2','parent':-1,'pivot':[4,12,-6],'rot':[0,0,0],'cubes':[leg2]},
      {'name':'leg3','parent':-1,'pivot':[-4,12,-6],'rot':[0,0,0],'cubes':[leg3]},
    ]
    return bones

buf=bytearray(b'OSG2')
def u8(x): buf.extend(struct.pack('<B',x))
def u16(x): buf.extend(struct.pack('<H',x))
def i16(x): buf.extend(struct.pack('<h',x))
def f32(x): buf.extend(struct.pack('<f',x))
def s(x):
    b=x.encode('utf-8'); u8(len(b)); buf.extend(b)

def write_model(name,tw,th,bones,anims):
    s(name); u16(tw); u16(th); u16(len(bones))
    for b in bones:
        s(b['name']); i16(b['parent'])
        for v in b['pivot']: f32(v)
        for v in b['rot']: f32(v)
        cubes=b['cubes']; u16(len(cubes))
        for c in cubes:
            for v in c['o']: f32(v)
            for v in c['s']: f32(v)
            f32(c.get('inflate',0.0))
            for v in c.get('pivot',[0,0,0]): f32(v)
            for v in c.get('rot',[0,0,0]): f32(v)
            u8(c.get('mirror',0))
            for r,flip in c['faces']:
                for v in r: f32(v)
                u8(flip)
    u16(len(anims))
    for an,length,loop,abones in anims:
        s(an); f32(length); u8(loop); u16(len(abones))
        for bn,tracks in abones:
            s(bn); u8(len(tracks))
            for kind,keys in tracks:
                u8(kind); u16(len(keys))
                for t,v in keys:
                    f32(t); f32(v[0]); f32(v[1]); f32(v[2])

write_model('cow',64,32,cow_model(),[])
for gf in geo_files:
    d=json.load(open(f'{ASSET}/geo/{gf}')); g=d['minecraft:geometry'][0]; desc=g['description']
    tw=desc['texture_width']; th=desc['texture_height']
    rawbones=g.get('bones',[]); names=[b['name'] for b in rawbones]; idx={n:i for i,n in enumerate(names)}
    bones=[]
    for b in rawbones:
        parent=idx.get(b.get('parent'),-1) if b.get('parent') else -1
        pivot=b.get('pivot',[0,0,0]); rot=b.get('rotation',[0,0,0])
        cubes=[]
        for c in b.get('cubes',[]):
            origin=c.get('origin',[0,0,0]); size=c.get('size',[0,0,0]); mirror=1 if c.get('mirror') else 0
            uv=c.get('uv',[0,0])
            if isinstance(uv,dict):
                fpx={}
                for k in ['down','up','north','south','west','east']:
                    fv=uv.get(k,{})
                    uv0=fv.get('uv',[0,0]); us=fv.get('uv_size',[0,0])
                    r=[uv0[0],uv0[1],uv0[0]+us[0],uv0[1]+us[1]]
                    flip=(1 if us[0]<0 else 0)|(2 if us[1]<0 else 0)
                    fpx[k]=(r,flip)
            else:
                f=boxuv_faces(uv,*[math.floor(x) for x in size])
                fpx={k:((f[k][0],f[k][1],f[k][2],f[k][3]), (2 if k=='down' else 0)) for k in f}
            cubes.append(mk_cube(origin,size,fpx,tw,th,
                                 c.get('inflate',0.0), c.get('pivot',[0,0,0]), c.get('rotation',[0,0,0]), mirror))
        bones.append({'name':b['name'],'parent':parent,'pivot':pivot,'rot':rot,'cubes':cubes})
    anims=load_anim(f'{ASSET}/animations/{anim_of_geo.get(gf)}',gf) if anim_of_geo.get(gf) else []
    write_model(gf,tw,th,bones,anims)

full=bytes(buf[:4])+struct.pack('<H',1+len(geo_files))+bytes(buf[4:])
open(f'{ROOT}/assets/orespawn/geo.bin','wb').write(full)

# ---------- mobs_data.rs ----------
out=[]
out.append('// Generated by tools/gen_geo_bin.py from Craziness Awakened 5.1.1 assets + entity classes.')
out.append('#[derive(Clone, Copy)]')
out.append('pub struct MobDef { pub name: &\'static str, pub model: &\'static str, pub texture: &\'static str, pub scale: f32, pub hostile: bool, pub damage: f32, pub speed: f32, pub flying: bool, pub aquatic: bool, pub flyer: bool }')
out.append('pub static MOBS: &[MobDef] = &[')
for name in sorted(mobs):
    v=info[name]; a=v['attrs']
    hp=a.get('minecraft:max_health',20); spd=a.get('minecraft:movement_speed',0.25); atk=a.get('minecraft:attack_damage',3.0)
    fk=find_key(name); rn=rpair[fk] if fk else ''
    ent=None
    if fk:
        rs=open(f'{SRC}/client/renderer/{rn}.java').read(); m=re.search(r'GeoEntityRenderer<(\w+)>',rs); ent=m.group(1) if m else None
    if not ent:
        cls=''.join(w.capitalize() for w in name.split('_'))+'Entity'; ent=cls
    es=open(f'{SRC}/entity/{ent}.java').read() if os.path.exists(f'{SRC}/entity/{ent}.java') else ''
    ext=re.search(r'public class \w+\s+extends ([\w.]+)',es); superc=ext.group(1) if ext else ''
    flyer=('FlyingMob' in superc) or name in ('mothra','butterfly','moth','bird','vortex','wasp','flame_moth','black_and_white_butterfly','gray_bird','brown_bird','pink_bird','green_bird','blue_bird','laser')
    aquatic=('WaterAnimal' in superc) or name in ('whale','irukanji','attack_squid','sea_monster','sea_viper','water_dragon','the_kraken','rainbow_crab','passivesquid','luckyduck')
    out.append(f'    MobDef {{ name: "{name}", model: "{v["geo"]}", texture: "orespawn:entity/{v["texture"]}", scale: {v["scale"]:.4f}, hostile: {str(v["hostile"]).lower()}, damage: {atk:.2f}, speed: {spd:.3f}, flying: {str(flyer or aquatic).lower()}, aquatic: {str(aquatic).lower()}, flyer: {str(flyer).lower()} }},')
out.append('];')
open(f'{ROOT}/src/mobs_data.rs','w').write('\n'.join(out)+'\n')
json.dump(info,open('/tmp/orespawn_geo_info.json','w'),ensure_ascii=False,indent=1)
print('models',1+len(geo_files),'bin bytes',len(full),'mobs',len(mobs),'hostile',sum(v['hostile'] for v in info.values()))