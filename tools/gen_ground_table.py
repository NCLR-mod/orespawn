import struct,re,math,json
root='/home/user/Doubao/chats/38413045941504549/orespawn'
b=open(root+'/assets/orespawn/geo.bin','rb').read();p=4
def take(n):
 global p
 s=b[p:p+n];p+=n;return s
def u8():return take(1)[0]
def u16():return struct.unpack('<H',take(2))[0]
def i16():return struct.unpack('<h',take(2))[0]
def f32():return struct.unpack('<f',take(4))[0]
def v3():return tuple(f32() for _ in range(3))
def st():return take(u8()).decode()
models={}
assert b[:4]==b'OSG2'
for _ in range(u16()):
 name=st();tw=u16();th=u16();nb=u16();bones=[]
 for _ in range(nb):
  bn=st();par=i16();piv=v3();rot=v3();cubes=[]
  for _ in range(u16()):
   o=v3();s=v3();inf=f32();cpiv=v3();crot=v3();mirror=u8();take(6*17);cubes.append((o,s,inf,cpiv,crot))
  bones.append({'name':bn,'parent':par,'pivot':piv,'rot':rot,'cubes':cubes,'children':[]})
 for i,bn in enumerate(bones):
  if bn['parent']>=0: bones[bn['parent']]['children'].append(i)
 anims=[]
 for _ in range(u16()):
  an=st();ln=f32();lp=u8();ab=[]
  for _ in range(u16()):
   bn=st();trs=[]
   for _ in range(u8()):
    kind=u8();keys=[]
    for _ in range(u16()):
     t=f32();v=v3();keys.append((t,v))
    trs.append((kind,keys))
   ab.append((bn,trs))
  anims.append({'name':an,'length':ln,'loop':lp,'bones':ab})
 models[name]={'bones':bones,'anims':anims}
def mm(a,b): return [[sum(a[i][k]*b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]
def ap(M,x,y,z): return (M[0][0]*x+M[0][1]*y+M[0][2]*z+M[0][3], M[1][0]*x+M[1][1]*y+M[1][2]*z+M[1][3], M[2][0]*x+M[2][1]*y+M[2][2]*z+M[2][3])
def T(x,y,z): return [[1,0,0,x],[0,1,0,y],[0,0,1,z],[0,0,0,1]]
def RX(d):
 r=math.radians(d); c=math.cos(r); s=math.sin(r); return [[1,0,0,0],[0,c,-s,0],[0,s,c,0],[0,0,0,1]]
def RY(d):
 r=math.radians(d); c=math.cos(r); s=math.sin(r); return [[c,0,s,0],[0,1,0,0],[-s,0,c,0],[0,0,0,1]]
def RZ(d):
 r=math.radians(d); c=math.cos(r); s=math.sin(r); return [[c,-s,0,0],[s,c,0,0],[0,0,1,0],[0,0,0,1]]
def SC(x,y,z): return [[x,0,0,0],[0,y,0,0],[0,0,z,0],[0,0,0,1]]
def rotm(raw):
 M=T(0,0,0)
 rz=raw[2]; ry=-raw[1]; rx=-raw[0]
 if abs(rz)>1e-4: M=mm(M,RZ(rz))
 if abs(ry)>1e-4: M=mm(M,RY(ry))
 if abs(rx)>1e-4: M=mm(M,RX(rx))
 return M
def sample(keys,t):
 if not keys: return None
 if t<=keys[0][0]: return keys[0][1]
 if t>=keys[-1][0]: return keys[-1][1]
 for a,bb in zip(keys,keys[1:]):
  if a[0]<=t<=bb[0]:
   u=(t-a[0])/max(1e-6,bb[0]-a[0])
   return tuple(a[1][i]+(bb[1][i]-a[1][i])*u for i in range(3))
 return keys[-1][1]
def pose(anim,bone,t):
 rot=[0,0,0];pos=[0,0,0];scl=[1,1,1]
 if anim:
  for bn,trs in anim['bones']:
   if bn!=bone: continue
   for kind,keys in trs:
    v=sample(keys,t)
    if v is None: continue
    if kind==0: rot=[rot[i]+v[i] for i in range(3)]
    elif kind==1: pos=list(v)
    else: scl=list(v)
 return rot,pos,scl
def min_y(model,anim,t):
 miny=[1e9]
 def rec(i,Mp,ppiv):
  bn=model['bones'][i]; ar,po,sc=pose(anim,bn['name'],t)
  piv=[-bn['pivot'][0],bn['pivot'][1],bn['pivot'][2]]
  dx=(piv[0]+ppiv[0]-po[0])/16; dy=(piv[1]-ppiv[1]+po[1])/16; dz=(piv[2]-ppiv[2]+po[2])/16
  M=mm(Mp,T(dx,dy,dz))
  M=mm(M,rotm([bn['rot'][0]+ar[0],bn['rot'][1]+ar[1],bn['rot'][2]+ar[2]]))
  M=mm(M,SC(max(sc[0],.001),max(sc[1],.001),max(sc[2],.001)))
  for o,sz,inf,cpiv,crot in bn['cubes']:
   infb=inf/16.0
   x0=-(o[0]+sz[0])/16-piv[0]/16-infb; x1=x0+sz[0]/16+2*infb
   y0=o[1]/16-piv[1]/16-infb; y1=y0+sz[1]/16+2*infb
   z0=o[2]/16-piv[2]/16-infb; z1=z0+sz[2]/16+2*infb
   C=T(0,0,0)
   if abs(crot[0])>1e-4 or abs(crot[1])>1e-4 or abs(crot[2])>1e-4:
    cp=((-cpiv[0]+bn['pivot'][0])/16,(cpiv[1]-bn['pivot'][1])/16,(cpiv[2]-bn['pivot'][2])/16)
    C=mm(mm(T(cp[0],cp[1],cp[2]),rotm(crot)),T(-cp[0],-cp[1],-cp[2]))
   MC=mm(M,C)
   for xx in (x0,x1):
    for yy in (y0,y1):
     for zz in (z0,z1):
      miny[0]=min(miny[0],ap(MC,xx,yy,zz)[1])
  for j in bn['children']: rec(j,M,bn['pivot'])
 for i,bn in enumerate(model['bones']):
  if bn['parent']<0: rec(i,[[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]],[0,0,0])
 return miny[0]
s=open(root+'/src/mobs_data.rs').read()
pat=re.compile(r'MobDef \{ name: "([^"]+)", model: "([^"]+)", texture: "([^"]+)", scale: ([\d.]+), hostile: (true|false), damage: ([\d.]+), speed: ([\d.]+), flying: (true|false), aquatic: (true|false), flyer: (true|false) \}')
ground_models=set()
for m in pat.finditer(s):
 name,mn,tex,sc,host,dmg,spd,fly,aqu,flyr=m.groups()
 if fly=='false' and mn!='cow': ground_models.add(mn)
N=16
entries={}
for mn in sorted(ground_models):
 model=models[mn]
 anims=model['anims']
 if not anims: continue
 walk=next((a for a in anims if 'walk' in a['name'].lower()),None)
 idle=next((a for a in anims if 'idle' in a['name'].lower()),None)
 if mn=='large_worm.geo.json':
  close=next((a for a in anims if a['name']=='CloseIdle'),None)
  if close: idle=close; walk=close
 choices=[]
 for chosen in (idle or walk or anims[0], walk or idle or anims[0]):
  if chosen['name'] not in [c['name'] for c in choices]: choices.append(chosen)
 for a in choices:
  ln=max(a['length'],0.001)
  tab=[]
  for i in range(N+1):
   t=ln*i/N
   my=min_y(model,a,t)
   tab.append(max(0.0, -my))
  if max(tab)>=5e-4: entries[(mn,a['name'])]=tab
out=['// Generated by tools/gen_ground_table.py from geo.bin: per-animation ground lift (model blocks).','pub fn offset(model: &str, anim: &str, phase: f32) -> f32 {','    let table: &[f32] = match (model, anim) {']
for (mn,an),tab in sorted(entries.items()):
 out.append(f'        ({json.dumps(mn)}, {json.dumps(an)}) => &[' + ', '.join(f'{v:.4f}' for v in tab) + '],')
out += ['        _ => return 0.0,','    };','    let n = table.len();','    if n < 2 { return 0.0; }','    let p = phase.clamp(0.0, 1.0) * (n - 1) as f32;','    let i = (p.floor() as usize).min(n - 2);','    let f = p - i as f32;','    table[i] * (1.0 - f) + table[i + 1] * f','}']
open(root+'/src/ground_data.rs','w').write('\n'.join(out)+'\n')
print('models',len(ground_models),'entries',len(entries))
for k,v in entries.items():
 if any(x in k[0] for x in ['large_worm','jumpybug','stinkbug','trex','king','mobzilla']):
  print(k,'max',round(max(v),3),'min',round(min(v),3))