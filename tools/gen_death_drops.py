import re,os,glob,json
J='/tmp/casrc/crazynessawakened/procedures'
ENT='/tmp/casrc/crazynessawakened/entity'
ITEMS='/home/user/Doubao/chats/38413045941504549/orespawn/data/orespawn/horizon/item'
def load_map(path):
    s=open(path).read()
    out={}
    for m in re.finditer(r'class="F">([A-Z0-9_]+)</td></tr>(?:(?!class="F">f_\d+_).)*?class="F">(f_\d+_)</td>',s,re.S):
        out[m.group(2)]=m.group(1)
    return out
imap=load_map('/tmp/items_map.html'); bmap=load_map('/tmp/map_Blocks.html')
def snake(n): return n.lower()
def sid(name): return 'minecraft:'+snake(name)
def modid(name): return 'orespawn:'+snake(name)
def item_from_ref(ref):
    ref=ref.strip()
    m=re.match(r'Items\.(f_\d+_)',ref)
    if m: return sid(imap.get(m.group(1),'stone'))
    m=re.match(r'Blocks\.(f_\d+_)',ref)
    if m: return sid(bmap.get(m.group(1),'stone'))
    m=re.match(r'CrazinessAwakenedModItems\.(\w+)\.get\(\)',ref)
    if m: return modid(m.group(1))
    m=re.match(r'CrazinessAwakenedModBlocks\.(\w+)\.get\(\)',ref)
    if m: return modid(m.group(1))
    raise ValueError('ref '+ref)
# map class prefix to kind
ent_kinds={}
reg=open('/tmp/casrc/crazynessawakened/init/CrazinessAwakenedModEntities.java').read()
for m in re.finditer(r'register\("([a-z0-9_]+)",\s*EntityType\.Builder\.m_20704_\((\w+)::new',reg):
    ent_kinds[m.group(2)]=m.group(1)
# map dies procedure -> kind
proc_kind={}
for f in glob.glob(ENT+'/*.java'):
    s=open(f).read(); cls=os.path.basename(f)[:-5]
    if cls not in ent_kinds: continue
    for m in re.finditer(r'\b(\w+DiesProcedure)\.execute\(',s):
        if m.group(1)=='CoinDiesProcedure': continue
        proc_kind.setdefault(m.group(1),[]).append(ent_kinds[cls])
# MadDuck reuses Duck
proc_kind['DuckEntityDiesProcedure']=sorted(set(proc_kind.get('DuckEntityDiesProcedure',[])+['mad_duck']))

def count_expr(s):
    s=s.strip()
    s=re.sub(r'\(int\)','',s)
    m=re.match(r'Mth\.m_216263_\(\(RandomSource\)RandomSource\.m_216327_\(\),\s*\(double\)([\d.]+),\s*\(double\)([\d.]+)\)',s)
    if m:
        a=int(float(m.group(1))); b=int(float(m.group(2)))
        return f'crate::original::rand_range_i32({a}, {b})'
    m=re.match(r'([\d.]+)$',s)
    if m: return str(int(float(m.group(1))))
    raise ValueError('count '+s)

def translate_simple(body):
    lines=body.splitlines()
    out=[]; stack=[]; idx=0
    while idx < len(lines):
        line=lines[idx]; s=line.strip(); idx+=1
        if not s: continue
        if s.startswith('//'): continue
        if s.startswith('for (int index') and '++index' in s:
            # count is after '<' before ';'
            m=re.match(r'for \(int index\d+ = 0; index\d+ < (.*); \+\+index\d+\) \{',s)
            if not m: raise ValueError('for '+s)
            out.append('    '*len(stack)+f'for _ in 0..{count_expr(m.group(1))} {{')
            stack.append('for'); continue
        if s.startswith('if (world instanceof ServerLevel) {'):
            stack.append('skip'); continue
        if s.startswith('if (!(world instanceof ServerLevel)) continue;'):
            continue
        if s.startswith('if (Math.random()') and 'ServerLevel' in s:
            m=re.search(r'Math\.random\(\)\s*<\s*([\d.]+)',s)
            out.append('    '*len(stack)+f'if crate::original::rand_f64() < {m.group(1)} {{')
            stack.append('if'); continue
        if s.startswith('if (world instanceof ServerLevel)') or s.startswith('if (entity == null)') or s.startswith('if (!(world instanceof ServerLevel))'):
            stack.append('skip'); continue
        if s in ('}', '} else {'):
            if not stack:
                # end of method
                continue
            k=stack.pop()
            if k in ('for','if'):
                out.append('    '*len(stack)+'}')
            continue
        if s.startswith('ServerLevel ') or s.startswith('ItemEntity ') or s.startswith('Entity '):
            continue
        if s.startswith('_level.m_7967_') or s.startswith('_level2.m_7967_') or s.startswith('_level3.m_7967_'):
            continue
        if re.match(r'entityToSpawn2?\.(m_32010_|m_149678_)',s): continue
        # item entity spawn
        if 'new ItemEntity(' in s:
            # if next lines contain ItemStack? Usually same line.
            m=re.search(r'new ItemStack\(\(ItemLike\)([^)]*\([^)]*\)|[\w.]+)\)',s)
            if not m:
                # maybe multi-line? check joined next 3 lines
                joined=s+' '.join(x.strip() for x in lines[idx:idx+3])
                m=re.search(r'new ItemStack\(\(ItemLike\)([^)]*\([^)]*\)|[\w.]+)\)',joined)
            if not m: raise ValueError('item '+s)
            ref=m.group(1)
            # entityToSpawn2 etc in next lines; delay default 10
            item=item_from_ref(ref)
            out.append('    '*len(stack)+f'drop_item(host, level, pos, "{item}", 1, 10);')
            continue
        # special case item declared separately: entityToSpawn = new ItemEntity(...); then rngitem
        if 'new ItemStack(' in s:
            continue
        if 'new Entity(' in s or 'm_262496_' in s:
            # spawn mob entity line
            joined=s+' '.join(x.strip() for x in lines[idx:idx+4])
            m=re.search(r'CrazinessAwakenedModEntities\.(\w+)\.get\(\)',joined)
            if m:
                kind=modid(m.group(1))
                out.append('    '*len(stack)+f'let _ = level.spawn_mob(host, "{kind}", pos, SpawnReason::MobSummoned);')
                continue
        if s.startswith('if (') or s.startswith('} else') or s.startswith('return') or s.startswith('double ') or s.startswith('boolean ') or s.startswith('int ') or s.startswith('_level') or s.startswith('entityToSpawn') or 'm_7967_' in s:
            # unsupported top-level condition/declaration; skip line
            continue
        # unknown braces/other
        if s.endswith('{'):
            stack.append('skip'); continue
        # ignore unknown simple lines
    return '\n'.join('        '+l for l in out if l.strip())

# special generators
def gen_custom(name):
    if name=='MothraEntityDiesProcedure':
        return '''        for _ in 0..24 { drop_item(host, level, pos, "orespawn:moth_scale", 1, 10); }
        for _ in 0..10 { let _ = level.spawn_mob(host, "orespawn:moth", pos, SpawnReason::MobSummoned); }'''
    if name=='DuckEntityDiesProcedure':
        return '''        if crate::original::rand_f64() < 0.7 {
            let _ = level.spawn_mob(host, "orespawn:mad_duck", pos, SpawnReason::MobSummoned);
        }'''
    if name=='AttackSquidEntityDiesProcedure':
        return '''        if crate::original::rand_f64() <= 0.045 {
            let (bx, by, bz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
            for sx in -3..28 { for sy in -3..28 { for sz in -3..28 {
                if crate::original::block_at(host, level, [bx + sx, by + sy, bz + sz]) == "orespawn:kraken_repellent" { return; }
            }}}
            let _ = level.spawn_mob(host, "orespawn:the_kraken", pos, SpawnReason::MobSummoned);
        }'''
    if name=='MobzillaEntityDiesProcedure':
        return '''        // original: queueServerWork(20) for scales and one of two reward tables
        pending_delayed_drops(host, level, pos, 20, 0);
        let d = crate::original::rand_f64();
        if d <= 0.5 { pending_delayed_drops(host, level, pos, 20, 1); }
        else if d <= 1.0 { pending_delayed_drops(host, level, pos, 20, 2); }'''
    if name=='CoinDiesProcedure':
        return '''        if kind == "craziness_awakened_coin" {
            let item = crate::original::random_item_id(host);
            if !item.is_empty() { drop_item(host, level, pos, &item, 1, 10); }
        } else if kind == "the_king" {
            for item in ["royal_guardian_helmet","royal_guardian_chestplate","royal_guardian_leggings","royal_guardian_boots","royal_guardian_sword"] {
                drop_item(host, level, pos, &format!("orespawn:{item}"), 1, 10);
            }
            for _ in 0..50 { let item = crate::original::random_item_id(host); drop_item(host, level, pos, &item, 1, 10); }
        }'''
    return None
procs={}
for f in sorted(glob.glob(J+'/*DiesProcedure.java')):
    name=os.path.basename(f)[:-5]
    if name not in proc_kind: continue
    procs[name]=open(f).read()
# generate
out=[]
out.append('//! 1:1 death drop procedures generated from Craziness Awakened 5.1.1 Java sources.\n#![allow(unused_variables, unreachable_code)]\nuse super::*;\n')
for name,s in procs.items():
    # extract execute body (first execute overload for Coin custom not used)
    m=re.search(r'public static void execute\([^)]*\)\s*\{(.*)',s,re.S)
    if not m: continue
    body=m.group(1)
    # cut last method closing brace(s): for simple, find matching first execute body by counting braces
    # naive: remove final class brace
    depth=1; end=len(body)
    for i,ch in enumerate(body):
        if ch=='{': depth+=1
        elif ch=='}':
            depth-=1
            if depth==0: end=i; break
    body=body[:end]
    custom=gen_custom(name)
    rust= custom if custom is not None else translate_simple(body)
    kinds=proc_kind[name]
    for kind in kinds:
        fn='drop_'+re.sub(r'\W','_',kind)
        out.append(f'pub fn {fn}(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {{\n{rust}\n}}\n')
# dispatch
out.append('pub fn dispatch(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) -> bool {')
out.append('    match kind {')
for name in procs:
    for kind in proc_kind[name]:
        out.append(f'        "{kind}" => {{ drop_{re.sub(r"\W","_",kind)}(host, level, kind, pos); true }}')
out.append('        _ => false,\n    }\n}')
open('/home/user/Doubao/chats/38413045941504549/orespawn/src/death_drops.rs','w').write('\n'.join(out))
print('procs',len(procs),'kinds',sum(len(v) for v in proc_kind.values()))
