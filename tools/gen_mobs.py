import json, os, shutil, re, hashlib
from PIL import Image, ImageDraw
ROOT='/home/user/Doubao/chats/38413045941504549/orespawn'
MOBS=json.load(open('/tmp/orespawn_mobs.json'))
ORIG='/tmp/craziness/assets/craziness_awakened'

# base -> (template, texture override or None, fire_immune)
T={
 'apple_cow':('minecraft:cow','orespawn:entity/apple_cow_red',False),
 'golden_apple_cow':('minecraft:cow','orespawn:entity/goldenapplecow',False),
 'enchanted_golden_apple_cow':('minecraft:cow','orespawn:entity/egoldenapplecow',False),
 'crystal_apple_cow':('minecraft:cow','orespawn:entity/swfvdc',False),
 'butterfly':('minecraft:allay',None,False),
 'duck':('minecraft:chicken',None,False),
 'mad_duck':('minecraft:zombie',None,False),
 'scorpion':('minecraft:cave_spider',None,False),
 'moth':('minecraft:allay',None,False),
 'mothra':('minecraft:phantom',None,True),
 'mantis':('minecraft:cave_spider',None,False),
 'mobzilla':('minecraft:ravager',None,False),
 'red_ant':('minecraft:silverfish',None,False),
 'trex':('minecraft:ravager',None,False),
 'robo_sniper':('minecraft:skeleton',None,True),
 'attack_squid':('minecraft:drowned',None,False),
 'robo_gunner':('minecraft:pillager',None,True),
 'hercules_beetle':('minecraft:spider',None,False),
 'the_kraken':('minecraft:guardian',None,False),
 'robo_pounder':('minecraft:iron_golem',None,True),
 'stink_bug':('minecraft:silverfish',None,False),
 'water_dragon':('minecraft:guardian',None,False),
 'rainbow_ant':('minecraft:silverfish',None,False),
 'robo_jeffery':('minecraft:ravager',None,True),
 'brown_ant':('minecraft:silverfish',None,False),
 'wasp':('minecraft:bee',None,False),
 'easter_bunny':('minecraft:rabbit',None,False),
 'bomb_bot':('minecraft:creeper',None,True),
 'termite':('minecraft:silverfish',None,False),
 'irukanji':('minecraft:pufferfish',None,False),
 'peacock':('minecraft:chicken',None,False),
 'rotator':('minecraft:armadillo',None,False),
 'dungeon_beast':('minecraft:zombie',None,False),
 'the_king':('minecraft:wither_skeleton',None,True),
 'large_worm':('minecraft:silverfish',None,False),
 'triffid':('minecraft:zombie',None,False),
 'wtf':('minecraft:zombie',None,False),
 'bird':('minecraft:parrot',None,False),
 'platypus':('minecraft:ocelot',None,False),
 'unstable_ant':('minecraft:silverfish',None,False),
 'emperor_scorpion':('minecraft:spider',None,False),
 'ent':('minecraft:iron_golem',None,False),
 'ent_minion':('minecraft:iron_golem',None,False),
 'rainbow_crab':('minecraft:axolotl',None,False),
 'basilisc':('minecraft:zombie',None,False),
 'nightmare':('minecraft:zombie_horse',None,True),
 'rat':('minecraft:silverfish',None,False),
 'alien':('minecraft:zombie',None,False),
 'sea_monster':('minecraft:guardian',None,False),
 'rhyno_beetle':('minecraft:spider',None,False),
 'vortex':('minecraft:allay',None,False),
 'dimetrodon':('minecraft:hoglin',None,False),
 'caterkiller':('minecraft:ravager',None,False),
 'nastysaurus':('minecraft:ravager',None,False),
 'terrible_terror':('minecraft:parrot',None,False),
 'molenoid':('minecraft:spider',None,False),
 'sea_viper':('minecraft:guardian',None,False),
 'jumpy_bug':('minecraft:ravager',None,False),
 'spit_bug':('minecraft:cave_spider',None,False),
 'camarasaurus':('minecraft:cow',None,False),
 'whale':('minecraft:dolphin',None,False),
 'baryonyx':('minecraft:hoglin',None,False),
}
ATTACK={'minecraft:zombie','minecraft:drowned','minecraft:skeleton','minecraft:pillager','minecraft:spider','minecraft:cave_spider','minecraft:guardian','minecraft:iron_golem','minecraft:ravager','minecraft:hoglin','minecraft:wither_skeleton','minecraft:phantom','minecraft:silverfish'}
ZH={
'apple_cow':'苹果牛','golden_apple_cow':'金苹果牛','enchanted_golden_apple_cow':'附魔金苹果牛','crystal_apple_cow':'水晶苹果牛','butterfly':'蝴蝶','duck':'鸭子','mad_duck':'疯狂鸭','scorpion':'蝎子','moth':'飞蛾','mothra':'魔斯拉','mantis':'螳螂','mobzilla':'莫兹拉','red_ant':'红蚂蚁','trex':'霸王龙','robo_sniper':'机械狙击手','attack_squid':'攻击鱿鱼','robo_gunner':'机械枪手','hercules_beetle':'大力神甲虫','the_kraken':'海妖','robo_pounder':'机械重击者','stink_bug':'臭虫','water_dragon':'水龙','rainbow_ant':'彩虹蚂蚁','robo_jeffery':'机械杰弗里','brown_ant':'棕蚂蚁','wasp':'黄蜂','easter_bunny':'复活节兔','bomb_bot':'炸弹机器人','termite':'白蚁','irukanji':'伊鲁坎吉水母','peacock':'孔雀','rotator':'旋转者','dungeon_beast':'地牢兽','the_king':'国王','large_worm':'巨型蠕虫','triffid':'三叶草怪','wtf':'未知生物','bird':'鸟','platypus':'鸭嘴兽','unstable_ant':'不稳定蚂蚁','emperor_scorpion':'帝王蝎','ent':'树人','ent_minion':'树人次级','rainbow_crab':'彩虹蟹','basilisc':'蛇怪','nightmare':'梦魇','rat':'老鼠','alien':'外星人','sea_monster':'海怪','rhyno_beetle':'犀牛甲虫','vortex':'漩涡','dimetrodon':'异齿龙','caterkiller':'毛虫杀手','nastysaurus':'邪恶龙','terrible_terror':'恐怖龙','molenoid':'鼹鼠怪','sea_viper':'海蝰蛇','jumpy_bug':'跳虫','spit_bug':'喷吐虫','camarasaurus':'圆顶龙','whale':'鲸鱼','baryonyx':'重爪龙'}

os.makedirs(f'{ROOT}/data/orespawn/horizon/entity_type',exist_ok=True)
os.makedirs(f'{ROOT}/data/orespawn/horizon/item',exist_ok=True)
os.makedirs(f'{ROOT}/assets/orespawn/items',exist_ok=True)
os.makedirs(f'{ROOT}/assets/orespawn/models/item',exist_ok=True)
os.makedirs(f'{ROOT}/assets/orespawn/textures/item',exist_ok=True)
os.makedirs(f'{ROOT}/assets/orespawn/textures/entity',exist_ok=True)
# copy original entity textures for later model work
for f in os.listdir(f'{ORIG}/textures/entities'):
    src=f'{ORIG}/textures/entities/{f}'
    if os.path.isfile(src): shutil.copy(src,f'{ROOT}/assets/orespawn/textures/entity/{f}')
en=json.load(open(f'{ROOT}/assets/orespawn/lang/en_us.json'))
zh=json.load(open(f'{ROOT}/assets/orespawn/lang/zh_cn.json'))
orig_en=json.load(open(f'{ORIG}/lang/en_us.json'))
# spawn egg pixel art
ov=Image.open(f'{ORIG}/textures/item/spawn_egg_overlay.png').convert('RGBA')
sil=[]
for y in range(16):
    for x in range(16):
        if 2<=x<=13 and 2<=y<=14:
            dx=(x-7.5)/6.0; dy=(y-8.5)/6.5
            if dx*dx+dy*dy<=1.0 and not (abs(dx)>0.72 and dy>0.35): sil.append((x,y))
def egg_png(path,c1,c2):
    im=Image.new('RGBA',(16,16),(0,0,0,0)); px=im.load()
    for x,y in sil:
        px[x,y]=(c1[0],c1[1],c1[2],255)
    # use original overlay non-transparent pixels as spots mask
    for y in range(16):
        for x in range(16):
            r,g,b,a=ov.getpixel((x,y))
            if a>100 and (x,y) in sil:
                if r<100: px[x,y]=(c2[0],c2[1],c2[2],255)
                elif r>200: px[x,y]=(255,255,255,255)
    # outline
    for x,y in sil:
        if x==0 or x==15 or y==0 or y==15 or (x-1,y) not in sil or (x+1,y) not in sil or (x,y-1) not in sil or (x,y+1) not in sil:
            r,g,b,a=px[x,y]; px[x,y]=(r*2//3,g*2//3,b*2//3,255)
    # 3 highlight pixels
    for x,y in [(6,4),(7,4),(6,5)]: px[x,y]=(min(255,px[x,y][0]+40),min(255,px[x,y][1]+40),min(255,px[x,y][2]+40),255)
    im.save(path)
def col(n):
    if n==-1: return None
    return ((n>>16)&255,(n>>8)&255,n&255)
egg_names=[]
for base,v in MOBS.items():
    template,tex,fire=T[base]
    attrs={'minecraft:max_health':v['attrs'].get('minecraft:max_health',20.0),'minecraft:movement_speed':v['attrs'].get('minecraft:movement_speed',0.25)}
    if template in ATTACK and 'minecraft:attack_damage' in v['attrs']: attrs['minecraft:attack_damage']=v['attrs']['minecraft:attack_damage']
    if template=='minecraft:zombie' and 'minecraft:armor' in v['attrs']: attrs['minecraft:armor']=v['attrs']['minecraft:armor']
    # cap absurd movement/speed values; keep originals
    et={'template':template,'attributes':attrs,'width':v['size'][0],'height':v['size'][1]}
    if tex: et['texture']=tex
    if fire: et['fire_immune']=True
    with open(f'{ROOT}/data/orespawn/horizon/entity_type/{base}.json','w') as f: json.dump(et,f,ensure_ascii=False,indent=2); f.write('\n')
    # spawn egg item
    egg=f'{base}_spawn_egg'
    with open(f'{ROOT}/data/orespawn/horizon/item/{egg}.json','w') as f:
        json.dump({'template':'minecraft:pig_spawn_egg','components':{'minecraft:entity_data':{'id':f'orespawn:{base}'}}},f,ensure_ascii=False,indent=2); f.write('\n')
    with open(f'{ROOT}/assets/orespawn/items/{egg}.json','w') as f:
        json.dump({'model':{'type':'minecraft:model','model':f'orespawn:item/{egg}'}},f,ensure_ascii=False,indent=2); f.write('\n')
    with open(f'{ROOT}/assets/orespawn/models/item/{egg}.json','w') as f:
        json.dump({'parent':'minecraft:item/generated','textures':{'layer0':f'orespawn:item/{egg}'}},f,ensure_ascii=False,indent=2); f.write('\n')
    png=f'{ROOT}/assets/orespawn/textures/item/{egg}.png'
    if base=='whale' and os.path.exists(f'{ORIG}/textures/item/whale_spawn_egg.png'):
        shutil.copy(f'{ORIG}/textures/item/whale_spawn_egg.png',png)
    else:
        c1=col(v['egg'][0]); c2=col(v['egg'][1])
        h=hashlib.md5(base.encode()).digest()
        if c1 is None: c1=(80+h[0]%140,80+h[1]%140,80+h[2]%140)
        if c2 is None: c2=(220-h[0]%100,220-h[1]%100,220-h[2]%100)
        egg_png(png,c1,c2)
    egg_names.append(f'orespawn:{egg}')
    en[f'entity.orespawn.{base}']=orig_en.get(f'entity.craziness_awakened.{base}',base.replace('_',' ').title())
    en[f'item.orespawn.{egg}']=orig_en.get(f'item.craziness_awakened.{egg}',base.replace('_',' ').title()+' Spawn Egg')
    zh[f'entity.orespawn.{base}']=ZH[base]
    zh[f'item.orespawn.{egg}']=ZH[base]+'生成蛋'
# creative tab
with open(f'{ROOT}/data/orespawn/horizon/creative_tab/mobs.json','w') as f:
    json.dump({'title':'itemGroup.orespawn.mobs','icon':'orespawn:apple_cow_spawn_egg','items':egg_names},f,ensure_ascii=False,indent=2); f.write('\n')
en['itemGroup.orespawn.mobs']='OreSpawn · Mobs'; zh['itemGroup.orespawn.mobs']='矿石菌种·生物'
for path,d in [(f'{ROOT}/assets/orespawn/lang/en_us.json',en),(f'{ROOT}/assets/orespawn/lang/zh_cn.json',zh)]:
    with open(path,'w') as f: json.dump(d,f,ensure_ascii=False,indent=2); f.write('\n')
print('mobs',len(MOBS),'eggs',len(egg_names))
