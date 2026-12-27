import json, os, shutil
ROOT='/home/user/Doubao/chats/38413045941504549/orespawn'
ITEM=os.path.join(ROOT,'data/orespawn/horizon/item')
S=json.load(open('/tmp/orespawn_stats.json'))
ENCH={
 'ultimate_pickaxe':{'efficiency':5,'fortune':3},
 'ultimate_axe':{'efficiency':5},
 'ultimate_shovel':{'efficiency':5},
 'ultimate_sword':{'looting':5,'fire_aspect':1,'sharpness':5,'knockback':3,'smite':5,'bane_of_arthropods':5},
 'ultimate_battle_axe':{'looting':3,'fire_aspect':1},
 'ultimate_fishing_rod':{'luck_of_the_sea':3,'lure':3,'unbreaking':3},
 'ultimate_bow':{'infinity':1,'flame':3,'power':5,'punch':5},
 'bighamy':{'knockback':5},
 'nightmare_sword':{'sharpness':3,'fire_aspect':10,'sweeping_edge':3},
 'prismatic_reaper':{'sweeping_edge':5},
 'emeralds_pickaxe':{'silk_touch':1},
}
for pid in ['ultimate_armor_helmet','ultimate_armor_chestplate','ultimate_armor_leggings','ultimate_armor_boots']:
    ENCH[pid]={'protection':5,'fire_protection':5,'blast_protection':5,'projectile_protection':5}
for pid in ['royal_guardian_helmet','royal_guardian_chestplate','royal_guardian_leggings','royal_guardian_boots']:
    ENCH[pid]={'protection':10,'fire_protection':10,'blast_protection':10,'projectile_protection':10}
ENCH['royal_guardian_boots'].update({'feather_falling':10,'soul_speed':5})
ENCH['royal_guardian_helmet'].update({'respiration':3,'aqua_affinity':3})
ENCH['royal_guardian_leggings'].update({'swift_sneak':10})
for pid in ['mobzillas_helmet','mobzillas_chestplate','mobzillas_leggings','mobzillas_boots']:
    ENCH[pid]={'protection':10}
for pid in ['mothra_scale_helmet','mothra_scale_chestplate','mothra_scale_leggings','mothra_scale_boots']:
    ENCH[pid]={'protection':4,'fire_protection':4,'blast_protection':4,'projectile_protection':4}
ENCH['mothra_scale_boots']['feather_falling']=4
for pid in ['lavaa_eel_helmet','lavaa_eel_chestplate','lavaa_eel_leggings','lavaa_eel_boots']:
    ENCH[pid]={'protection':3,'fire_protection':10,'blast_protection':3,'projectile_protection':3}
for pid in ['rhyno_helmet','rhyno_chestplate','rhyno_leggings','rhyno_boots']:
    ENCH[pid]={'protection':7,'fire_protection':7,'blast_protection':7,'projectile_protection':7}
NEW_ARMOR={
 'lapis':('lapis',[2,5,7,2],17,0.3,0.0,'item.armor.equip_netherite','lapislayer_1_layer_1.png','lapislayer_1_layer_2.png'),
 'lavaa_eel':('lavaa_eel',[2,5,7,2],37,2.4,0.0,'item.armor.equip_netherite','ill_layer_1.png','ill_layer_2.png'),
 'mothra_scale':('mothra_scale',[8,5,7,2],25,3.0,0.0,'item.armor.equip_diamond','mothscale_armor_layer_1.png','mothscale_armor_layer_2.png'),
 'peacock_feathers':('peacock',[2,4,5,2],15,0.5,0.2,'item.armor.equip_netherite','peacock__layer_1.png','peacock__layer_2.png'),
 'rhyno':('rhyno',[7,10,11,7],85,4.2,0.2,'item.armor.equip_netherite','rino_layer_1.png','rino_layer_2.png'),
}
SLOT_IDX={'boots':0,'leggings':1,'chestplate':2,'helmet':3}
DUR_BASE={'boots':13,'leggings':15,'chestplate':16,'helmet':11}
SLOT_ATTR={'boots':'feet','leggings':'legs','chestplate':'chest','helmet':'head'}
SLOT_TEMPLATE={'boots':'diamond_boots','leggings':'diamond_leggings','chestplate':'diamond_chestplate','helmet':'diamond_helmet'}
def load(pid): return json.load(open(os.path.join(ITEM,pid+'.json')))
def save(pid,d):
    with open(os.path.join(ITEM,pid+'.json'),'w') as f: json.dump(d,f,ensure_ascii=False,indent=2); f.write('\n')
def comp(d):
    d.setdefault('components',{})
    return d['components']
def apply_common(pid,v,d):
    if v.get('rarity') and v['rarity']!='COMMON': d['rarity']=v['rarity'].lower()
    if v.get('fire'): comp(d)['minecraft:damage_resistant']={'types':'#minecraft:is_fire'}
    if pid in ENCH: comp(d)['minecraft:enchantments']={('minecraft:'+k):val for k,val in ENCH[pid].items()}
for pid,v in S.items():
    path=os.path.join(ITEM,pid+'.json')
    if not os.path.exists(path): continue
    d=load(pid)
    if 'food' not in v and d.get('template')=='minecraft:apple': d['template']='minecraft:iron_ingot'
    apply_common(pid,v,d)
    c=comp(d)
    if 'food' in v:
        if d.get('template')=='minecraft:iron_ingot': d['template']='minecraft:apple'
        f=v['food']; food={'nutrition':f['nutrition'],'saturation':f['saturation']}
        if f.get('always'): food['can_always_eat']=True
        c['minecraft:food']=food
        if f.get('always') or pid.endswith('_milk') or pid=='tropical_coconut_drink':
            c['minecraft:consumable']={'consume_seconds':1.6,'animation':'drink','sound':'minecraft:entity.generic.drink','has_consume_particles':True}
        if pid in ('apple_milk','golden_apple_milk','enchanted_golden_apple_milk','crystal_apple_milk'):
            c['minecraft:use_remainder']={'id':'minecraft:bucket','count':1}
        if pid=='tropical_coconut_drink':
            c['minecraft:use_remainder']={'id':'orespawn:coconut','count':1}
    if 'tier' in v and 'weapon' in v:
        t=v['tier']; w=v['weapon']
        c['minecraft:max_damage']=t['uses']
        c['minecraft:attribute_modifiers']=[
            {'type':'minecraft:attack_damage','id':'orespawn:base_attack_damage','amount':float(t['attack_bonus'])+float(w['damage']),'operation':'add_value','slot':'mainhand'},
            {'type':'minecraft:attack_speed','id':'orespawn:base_attack_speed','amount':float(w['speed_mod']),'operation':'add_value','slot':'mainhand'},
        ]
        tmpl=d.get('template','')
        tag=None
        if 'pickaxe' in tmpl: tag='#minecraft:mineable/pickaxe'
        elif 'axe' in tmpl: tag='#minecraft:mineable/axe'
        elif 'shovel' in tmpl: tag='#minecraft:mineable/shovel'
        elif 'hoe' in tmpl: tag='#minecraft:mineable/hoe'
        if tag:
            c['minecraft:tool']={'rules':[{'blocks':tag,'speed':float(t['speed']),'correct_for_drops':True}],'default_mining_speed':1.0,'damage_per_block':1}
    if pid=='jumpy_boots':
        d['template']='minecraft:diamond_boots'
        c['minecraft:max_damage']=520
        c['minecraft:attribute_modifiers']=[
            {'type':'minecraft:armor','id':'orespawn:base_armor','amount':3,'operation':'add_value','slot':'feet'},
            {'type':'minecraft:armor_toughness','id':'orespawn:base_armor_toughness','amount':2.7,'operation':'add_value','slot':'feet'},
            {'type':'minecraft:knockback_resistance','id':'orespawn:base_knockback_resistance','amount':0.1,'operation':'add_value','slot':'feet'}]
        c['minecraft:equippable']={'slot':'feet','asset_id':'orespawn:jumpy','equip_sound':'item.armor.equip_netherite','damage_on_hurt':True}
    if 'armor' in v:
        prefix=next((p for p in NEW_ARMOR if pid.startswith(p+'_')),None)
        if prefix:
            asset,defs,mult,tough,kb,sound,l1,l2=NEW_ARMOR[prefix]
            slot=v['armor']['slot']; idx=SLOT_IDX[slot]
            d['template']='minecraft:'+SLOT_TEMPLATE[slot]
            c['minecraft:max_damage']=DUR_BASE[slot]*mult
            c['minecraft:attribute_modifiers']=[
                {'type':'minecraft:armor','id':'orespawn:base_armor','amount':defs[idx],'operation':'add_value','slot':SLOT_ATTR[slot]},
                {'type':'minecraft:armor_toughness','id':'orespawn:base_armor_toughness','amount':tough,'operation':'add_value','slot':SLOT_ATTR[slot]},
                {'type':'minecraft:knockback_resistance','id':'orespawn:base_knockback_resistance','amount':kb,'operation':'add_value','slot':SLOT_ATTR[slot]}]
            c['minecraft:equippable']={'slot':SLOT_ATTR[slot],'asset_id':'orespawn:'+asset,'equip_sound':sound,'damage_on_hurt':True}
    save(pid,d)
src='/tmp/craziness/assets/craziness_awakened/textures/models/armor'
dst=os.path.join(ROOT,'assets/orespawn/textures/entity/equipment')
for prefix,(asset,defs,mult,tough,kb,sound,l1,l2) in NEW_ARMOR.items():
    os.makedirs(os.path.join(dst,'humanoid'),exist_ok=True)
    os.makedirs(os.path.join(dst,'humanoid_leggings'),exist_ok=True)
    shutil.copy(os.path.join(src,l1), os.path.join(dst,'humanoid',asset+'.png'))
    shutil.copy(os.path.join(src,l2), os.path.join(dst,'humanoid_leggings',asset+'.png'))
shutil.copy(os.path.join(src,'jumpy_boots_layer_1.png'), os.path.join(dst,'humanoid','jumpy.png'))
print('updated items, textures copied')
