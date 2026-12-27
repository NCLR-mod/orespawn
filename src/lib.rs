//! 矿石菌种 (OreSpawn) for NCLR Horizon.
//!
//! 0.6.0: item behaviours ported from Craziness Awakened 5.1.1.

use mod_api::*;

mod mobs_data;
mod geo_render;
mod ground_data;
mod item_ids;
mod original;
mod death_drops;
pub const ITEM_IDS: &[&str] = item_ids::ITEM_IDS;

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
static AI_TICK: AtomicU64 = AtomicU64::new(0);

struct ItemBehavior {
    id: &'static str,
}

fn look(host: &dyn ServerHost, entity: EntityRef) -> Option<([f64; 3], [f64; 3])> {
    let eye = entity.eye_position(host)?;
    let rot = entity.rotation(host)?;
    let yaw = f64::from(rot[0]).to_radians();
    let pitch = f64::from(rot[1]).to_radians();
    Some((eye, [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]))
}

fn ray_hit(host: &dyn ServerHost, level: LevelRef, eye: [f64; 3], dir: [f64; 3], max: f64) -> ([f64; 3], [i32; 3]) {
    let mut t = 0.75f64;
    let mut hit = [eye[0] + dir[0] * max, eye[1] + dir[1] * max, eye[2] + dir[2] * max];
    let mut bp = [hit[0].floor() as i32, hit[1].floor() as i32, hit[2].floor() as i32];
    while t < max {
        let p = [eye[0] + dir[0] * t, eye[1] + dir[1] * t, eye[2] + dir[2] * t];
        let b = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
        if let Some(state) = level.block_state(host, b) {
            if !host.block_states().is_air(state).unwrap_or(true) {
                hit = p;
                bp = b;
                break;
            }
        }
        t += 0.25;
    }
    (hit, bp)
}

fn first_entity_hit(host: &dyn ServerHost, level: LevelRef, eye: [f64; 3], to: [f64; 3], exclude: EntityRef) -> Option<EntityRef> {
    let hits = level.ray_trace_entities(host, eye, to, 0.3, Some(exclude))?;
    for h in hits {
        if h.entity.is_alive(host).unwrap_or(false) && host.living(h.entity).is_some() {
            return Some(h.entity);
        }
    }
    None
}

fn consume_one(host: &mut dyn ServerHost, living: LivingRef, hand: Hand, stack: &ItemStack) {
    let c = stack.count();
    if c <= 1 {
        let _ = living.set_hand_item(host, hand, None);
    } else { let mut s = stack.clone();
        let _ = s.set_count(c - 1);
        let _ = living.set_hand_item(host, hand, Some(s));
    }
}

fn damage_one(host: &mut dyn ServerHost, living: LivingRef, slot: EquipmentSlot) {
    let _ = living.hurt_and_break(host, slot, 1);
}

fn set_cooldown(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack, ticks: i32) {
    let group = host.item_cooldown_group(stack);
    let _ = player.set_item_cooldown(host, &group, ticks);
}

fn inventory_has(host: &dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    player.inventory_slots(host).map(|slots| {
        slots.iter().any(|(_, stack)| stack.count() > 0 && stack.item().id(host) == id)
    }).unwrap_or(false)
}

fn consume_inventory_item(host: &mut dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    let Some(slots) = player.inventory_slots(host) else { return false; };
    for (slot, stack) in slots {
        if stack.count() <= 0 || stack.item().id(host) != id { continue; }
        let count = stack.count();
        let next = if count <= 1 { None } else {
            let mut s = stack.clone();
            let _ = s.set_count(count - 1);
            Some(s)
        };
        return player.set_inventory_slot(host, slot, next).is_ok();
    }
    false
}

fn can_fire_ammo(host: &mut dyn ServerHost, player: PlayerRef, ammo: &str) -> Option<bool> {
    if player.is_creative(host).unwrap_or(false) { return Some(false); }
    if inventory_has(host, player, ammo) { Some(true) } else { None }
}

fn explode(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], source: Option<EntityRef>, radius: f32, break_blocks: bool, damage: bool) {
    let settings = ExplosionSettings {
        calculator: Some(ExplosionCalculator {
            explodes_blocks: break_blocks,
            damages_entities: damage,
            knockback_multiplier: Some(1.0),
            immune_blocks: None,
        }),
        ..Default::default()
    };
    if break_blocks {
        let _ = level.explode(host, source, pos, radius, false, ExplosionInteraction::Block, settings);
    } else {
        let _ = level.explode(host, source, pos, radius, false, ExplosionInteraction::None, settings);
    }
}

fn add_effect(host: &mut dyn ServerHost, living: LivingRef, id: &str, duration: i32, amplifier: i32, visible: bool, icon: bool) -> bool {
    if let Some(key) = host.effect_key(id) {
        living.add_effect(host, &ActiveEffect::new(key, duration, amplifier, false, visible, icon))
    } else {
        false
    }
}

fn place(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], id: &str) -> bool {
    let Some(state) = host.block_state_id(id) else { return false; };
    level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false)
}

fn is_air(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_state(host, pos).map(|s| host.block_states().is_air(s).unwrap_or(true)).unwrap_or(false)
}

fn give(host: &mut dyn ServerHost, player: PlayerRef, id: &str, count: u32) {
    if let Some(key) = Identifier::parse(id).ok().and_then(|i| host.item_key(&i)) {
        if let Some(stack) = ItemStack::new(key, count) {
            let _ = player.give_stack(host, stack);
        }
    }
}

fn tick_rand(host: &dyn ServerHost, level: LevelRef, n: i64) -> i64 {
    level.game_time(host).unwrap_or(0).rem_euclid(n.max(1))
}

fn server_use_item(host: &mut dyn ServerHost, id: &str, ev: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let player = host.player(ev.player)?;
    let entity = player.entity();
    let living = host.living(entity)?;
    let dim = host.dimension().to_owned();
    let level = host.level(&dim)?;
    let hand = ev.hand;
    let (eye, dir) = look(host, entity)?;
    let max = match id {
        "kraken_staff" | "ultimate_ray_gun" | "ultimate_trident" | "dynamite" => 40.0,
        "waterchargepoj" | "explodingrockk" | "wither_rockk" | "raygun" | "laser_charge" => 32.0,
        _ => 24.0,
    };
    let (hit, _bp) = ray_hit(host, level, eye, dir, max);
    let target = first_entity_hit(host, level, eye, hit, entity);
    match id {
        "thunder_staff" => {
            level.strike_lightning(host, hit, false);
            damage_one(host, living, EquipmentSlot::MainHand);
            set_cooldown(host, player, ev.stack, 15);
        }
        "kraken_staff" => {
            level.strike_lightning(host, hit, false);
            let _ = player.set_velocity(host, [-dir[0] * 1.1, -dir[1], -dir[2] * 1.1]);
            damage_one(host, living, EquipmentSlot::MainHand);
        }
        "raygun" => {
            if let Some(t) = target { let _ = t.hurt(host, "minecraft:generic", 5.0, None, Some(entity)); }
            damage_one(host, living, EquipmentSlot::MainHand);
            let _ = player.set_velocity(host, [-dir[0] * 2.2, -dir[1] * 2.0, -dir[2] * 2.2]);
        }
        "ultimate_ray_gun" => {
            if let Some(t) = target { let _ = t.hurt(host, "minecraft:generic", 12.0, None, Some(entity)); }
            explode(host, level, hit, Some(entity), 1.5, false, true);
            damage_one(host, living, EquipmentSlot::MainHand);
            let _ = player.set_velocity(host, [-dir[0] * 3.3, -dir[1] * 3.0, -dir[2] * 3.3]);
        }
        "laser_charge" => {
            if let Some(t) = target { let _ = t.hurt(host, "minecraft:generic", 3.0, None, Some(entity)); }
            consume_one(host, living, hand, ev.stack);
        }
        "waterchargepoj" => {
            explode(host, level, hit, Some(entity), 1.5, false, true);
            consume_one(host, living, hand, ev.stack);
        }
        "squid_zooka" => {
            if let Some(t) = target {
                let _ = t.hurt(host, "minecraft:generic", 1.0, None, Some(entity));
                let _ = t.set_velocity(host, [dir[0] * 1.2, 0.2, dir[2] * 1.2]);
            }
            damage_one(host, living, EquipmentSlot::MainHand);
        }
        "dynamite" => {
            explode(host, level, hit, Some(entity), 3.0, true, true);
            consume_one(host, living, hand, ev.stack);
        }
        "normal_rock" => {
            if let Some(t) = target { let _ = t.hurt(host, "minecraft:generic", 2.0, None, Some(entity)); }
            consume_one(host, living, hand, ev.stack);
        }
        "explodingrockk" => {
            explode(host, level, hit, Some(entity), 2.5, true, true);
            consume_one(host, living, hand, ev.stack);
        }
        "wither_rockk" => {
            explode(host, level, hit, Some(entity), 2.0, true, true);
            if let Some(list) = level.entities_in(host, [hit[0] - 4.0, hit[1] - 4.0, hit[2] - 4.0], [hit[0] + 4.0, hit[1] + 4.0, hit[2] + 4.0]) {
                for e in list {
                    if e != entity {
                        if let Some(l) = host.living(e) { add_effect(host, l, "minecraft:wither", 200, 1, true, true); }
                    }
                }
            }
            consume_one(host, living, hand, ev.stack);
        }
        "ultimate_bow" => {
            if let Ok(arrow_id) = Identifier::parse("minecraft:arrow") {
                if let Some(key) = host.item_key(&arrow_id) {
                    let ammo = ItemStack::of(key);
                    if let Some(proj) = host.spawn_projectile_from_rotation(living, &arrow_id, &ammo, 0.0, 3.0, 3.0) {
                        let _ = proj.set_base_damage(host, 8.0);
                        let _ = proj.entity().set_remaining_fire_ticks(host, 100);
                    }
                }
            }
            damage_one(host, living, EquipmentSlot::MainHand);
            set_cooldown(host, player, ev.stack, 3);
        }
        "ultimate_trident" => {
            let Some(spend) = can_fire_ammo(host, player, "orespawn:ultimate_trident") else { return Some(InteractionResult::Pass); };
            if let Ok(arrow_id) = Identifier::parse("minecraft:arrow") {
                if let Some(key) = host.item_key(&arrow_id) {
                    let ammo = ItemStack::of(key);
                    if let Some(proj) = host.spawn_projectile_from_rotation(living, &arrow_id, &ammo, 0.0, 2.5, 1.0) {
                        let _ = proj.set_base_damage(host, 35.0);
                    }
                }
            }
            damage_one(host, living, EquipmentSlot::MainHand);
            if spend { consume_inventory_item(host, player, "orespawn:ultimate_trident"); }
        }
        "skate_string_bow" => {
            let Some(spend) = can_fire_ammo(host, player, "orespawn:irukanji_arrow") else { return Some(InteractionResult::Pass); };
            if let Ok(arrow_id) = Identifier::parse("minecraft:arrow") {
                if let Some(key) = host.item_key(&arrow_id) {
                    let ammo = ItemStack::of(key);
                    if let Some(proj) = host.spawn_projectile_from_rotation(living, &arrow_id, &ammo, 0.0, 2.0, 1.0) {
                        let _ = proj.set_base_damage(host, 15.0);
                    }
                }
            }
            if spend { consume_inventory_item(host, player, "orespawn:irukanji_arrow"); }
        }
        "robo_rifle" | "icicle_launcher" | "emperor_scorpion_blow_dart" => {
            let (ammo_id, dmg) = match id {
                "robo_rifle" => ("orespawn:laser_charge", 8.0),
                "icicle_launcher" => ("orespawn:icicle", 10.0),
                _ => ("orespawn:stinger_dart", 25.0),
            };
            let Some(spend) = can_fire_ammo(host, player, ammo_id) else { return Some(InteractionResult::Pass); };
            if let Some(t) = target { let _ = t.hurt(host, "minecraft:generic", dmg, None, Some(entity)); }
            damage_one(host, living, EquipmentSlot::MainHand);
            if spend { consume_inventory_item(host, player, ammo_id); }
        }
        "impact" => {
            let pos = entity.position(host).unwrap_or(hit);
            if let Some(list) = level.entities_in(host, [pos[0] - 4.0, pos[1] - 4.0, pos[2] - 4.0], [pos[0] + 4.0, pos[1] + 4.0, pos[2] + 4.0]) {
                let g0 = level.game_time(host).unwrap_or(0);
                for e in list {
                    if host.living(e).map(|l| l.player(host).is_none()).unwrap_or(false) {
                        let _ = e.hurt(host, "minecraft:magic", 45.0, None, Some(entity));
                        let g = g0.wrapping_add(e.id() as i64 * 131);
                        let vx = 1.0 + (g.rem_euclid(2001) as f64) / 1000.0;
                        let vz = 1.0 + ((g.wrapping_mul(7).wrapping_add(13)).rem_euclid(2001) as f64) / 1000.0;
                        let _ = e.set_velocity(host, [vx, 3.0, vz]);
                    }
                }
            }
            set_cooldown(host, player, ev.stack, 1500);
        }
        "zeus_beetle_hammer" => {
            let _ = player.set_velocity(host, [dir[0] * 4.1, 0.0, dir[2] * 4.1]);
            let pos = entity.position(host).unwrap_or(hit);
            explode(host, level, pos, Some(entity), 2.0, false, true);
            set_cooldown(host, player, ev.stack, 600);
        }
        "duct_tape" => {
            if let Some(mut main) = living.hand_item(host, Hand::Main) {
                let d = main.damage();
                if d > 0 {
                    main.set_damage(d.saturating_sub(200));
                    let _ = living.set_hand_item(host, Hand::Main, Some(main));
                    if tick_rand(host, level, 20) == 0 { consume_one(host, living, hand, ev.stack); }
                }
            }
        }
        "download_gift" => {
            let r = tick_rand(host, level, 3);
            let sword = match r { 0 => "orespawn:emeralds_sword", 1 => "orespawn:amethyst_sword", _ => "orespawn:rubys_sword" };
            give(host, player, sword, 1);
            give(host, player, "orespawn:craziness_cube", 3);
            give(host, player, "orespawn:blt", 10);
            give(host, player, "minecraft:diamond", 15);
            consume_one(host, living, hand, ev.stack);
        }
        "experience_catcher" => {
            let pts = (tick_rand(host, level, 7) + 1) as u32;
            let _ = player.give_experience_points(host, pts);
            if tick_rand(host, level, 25) == 0 { consume_one(host, living, hand, ev.stack); }
        }
        "sifter" => {
            if tick_rand(host, level, 15) == 0 {
                let picks = ["minecraft:diamond", "minecraft:emerald", "orespawn:rock_fish", "minecraft:iron_ingot", "minecraft:gold_ingot", "orespawn:ruby"];
                let pick = picks[(tick_rand(host, level, picks.len() as i64)) as usize];
                give(host, player, pick, 1);
            }
        }
        "miners_dream" => {
            let pos = entity.position(host).unwrap_or(hit);
            let (cx, cy, cz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
            let air = host.block_state_id("minecraft:air");
            if let Some(air) = air {
                for dy in -2..=2 {
                    for dx in -11..=11 {
                        for dz in -11..=11 {
                            let p = [cx + dx, cy + dy, cz + dz];
                            if let Some(state) = level.block_state(host, p) {
                                if let Some(name) = host.block_state_string(state) {
                                    let n = name.split('[').next().unwrap_or("");
                                    if n.ends_with("stone") || n.ends_with("deepslate") || n.contains("_ore") || n.ends_with("granite") || n.ends_with("diorite") || n.ends_with("andesite") || n.contains("orespawn:compressed_stone") || n.contains("orespawn:corrupted_stone") {
                                        let _ = level.set_block(host, p, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
                                    }
                                }
                            }
                        }
                    }
                }
                for (dx, dz) in [(4, 4), (-4, 4), (-4, -4), (4, -4)] {
                    let _ = place(host, level, [cx + dx, cy - 2, cz + dz], "minecraft:glowstone");
                }
            }
            consume_one(host, living, hand, ev.stack);
        }
        _ => return None,
    }
    Some(InteractionResult::SuccessServer)
}

fn server_use_on(host: &mut dyn ServerHost, id: &str, ev: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
    let player = host.player(ev.player)?;
    let entity = player.entity();
    let living = host.living(entity)?;
    let dim = host.dimension().to_owned();
    let level = host.level(&dim)?;
    let target = [ev.pos[0] + ev.face[0], ev.pos[1] + ev.face[1], ev.pos[2] + ev.face[2]];
    match id {
        "creep_reppelent" => {
            if ev.face == [0, 1, 0] && is_air(host, level, target) {
                if place(host, level, target, "orespawn:creeper_repellent") { consume_one(host, living, ev.hand, ev.stack); }
            }
        }
        "krakk_repllent" => {
            if ev.face == [0, 1, 0] && is_air(host, level, target) {
                if place(host, level, target, "orespawn:kraken_repellent") { consume_one(host, living, ev.hand, ev.stack); }
            }
        }
        "extreme_torch" => {
            if ev.face == [0, 1, 0] && is_air(host, level, target) {
                if place(host, level, target, "orespawn:ext__torch") { consume_one(host, living, ev.hand, ev.stack); }
            }
        }
        "strawberry_plant" => {
            if is_air(host, level, target) {
                if place(host, level, target, "orespawn:strawberryplant_0") { consume_one(host, living, ev.hand, ev.stack); }
            }
        }
        "instantaneous_shelter" => {
            let p = target;
            for dx in -2..=2 { for dz in -2..=2 { for dy in 0..=3 {
                let wall = dx == -2 || dx == 2 || dz == -2 || dz == 2 || dy == 3;
                if wall {
                    let corner = (dx == -2 || dx == 2) && (dz == -2 || dz == 2);
                    let _ = place(host, level, [p[0]+dx, p[1]+dy, p[2]+dz], if corner { "minecraft:cobblestone" } else { "minecraft:oak_planks" });
                } else if dy <= 1 {
                    let _ = place(host, level, [p[0]+dx, p[1]+dy, p[2]+dz], "minecraft:air");
                }
            }}}
            let _ = place(host, level, [p[0], p[1], p[2]], "minecraft:air");
            let _ = place(host, level, [p[0], p[1]+1, p[2]], "minecraft:air");
            consume_one(host, living, ev.hand, ev.stack);
        }
        "placeable_island" => {
            let cy = target[1] + 20;
            for dx in -4..=4 { for dz in -4..=4 {
                if dx*dx + dz*dz <= 17 {
                    let _ = place(host, level, [target[0]+dx, cy, target[2]+dz], if dx*dx+dz*dz > 10 { "minecraft:dirt" } else { "minecraft:grass_block" });
                    if dx*dx+dz*dz <= 12 { let _ = place(host, level, [target[0]+dx, cy-1, target[2]+dz], "minecraft:dirt"); }
                }
            }}
            for y in 1..=4 { let _ = place(host, level, [target[0], cy+y, target[2]], "minecraft:oak_log"); }
            consume_one(host, living, ev.hand, ev.stack);
        }
        "experience_tree_seed" => {
            let bx = target[0] + 3; let bz = target[2] + 3; let by = target[1];
            for y in 1..=4 { let _ = place(host, level, [bx, by+y, bz], "minecraft:oak_log"); }
            consume_one(host, living, ev.hand, ev.stack);
        }
        "instantaneous_garden" => {
            for dx in -2..=2 { for dz in -2..=2 {
                if dx*dx + dz*dz <= 5 {
                    let _ = place(host, level, [target[0]+dx, target[1], target[2]+dz], "minecraft:farmland");
                    if (dx + dz).rem_euclid(2) == 0 { let _ = place(host, level, [target[0]+dx, target[1]+1, target[2]+dz], "minecraft:wheat[age=7]"); }
                }
            }}
        }
        "omgdontdoit" => {
            let bx = target[0]; let bz = target[2]; let by = target[1];
            for y in 1..=5 { let _ = place(host, level, [bx, by+y, bz], "minecraft:oak_log"); }
        }
        _ => return None,
    }
    Some(InteractionResult::SuccessServer)
}

fn server_hurt_enemy(host: &mut dyn ServerHost, id: &str, ev: &mut HurtEnemyEvent<'_>) {
    let Some(entity) = host.entity(ev.entity) else { return; };
    let Some(pos) = entity.position(host) else { return; };
    match id {
        "chainsaw" => {
            let dim = host.dimension().to_owned();
            let Some(level) = host.level(&dim) else { return; };
            if let Some(list) = level.entities_in(host, [pos[0]-4.0, pos[1]-4.0, pos[2]-4.0], [pos[0]+4.0, pos[1]+4.0, pos[2]+4.0]) {
                for e in list {
                    if Some(e) == host.entity(ev.entity) { continue; }
                    if let Some(l) = host.living(e) {
                        if l.player(host).is_some() { continue; }
                        let _ = e.hurt(host, "minecraft:magic", 15.0, None, None);
                    }
                }
            }
        }
        "attitude_adjuster" => {
            let dim = host.dimension().to_owned();
            if let Some(level) = host.level(&dim) { explode(host, level, pos, None, 1.0, true, true); }
        }
        "poison_sword" => {
            if let Some(l) = host.living(entity) { add_effect(host, l, "minecraft:poison", 250, 1, false, false); }
        }
        "dfbdfbhfdbergh" => {
            if let Some(l) = host.living(entity) { add_effect(host, l, "minecraft:poison", 100, 1, true, true); }
        }
        "creeper_launcher" => {
            let kind = entity.kind(host).map(|k| k.id(host)).unwrap_or_default();
            if kind == "minecraft:creeper" {
                let _ = entity.set_velocity(host, [0.0, 5.0, 0.0]);
            }
        }
        "crystal_error_sword" => {
            let dim = host.dimension().to_owned();
            if let Some(level) = host.level(&dim) {
                if tick_rand(host, level, 10) == 0 {
                    let _ = host.summon(&dim, "minecraft:tnt", pos, Compound::new());
                }
            }
        }
        "experience_sword" => {
            let dim = host.dimension().to_owned();
            if let Some(level) = host.level(&dim) {
                if tick_rand(host, level, 10) == 0 {
                    let _ = host.summon(&dim, "minecraft:experience_orb", pos, Compound::new());
                }
            }
        }
        "worm_dagger" => {
            let Some(victim) = host.living(entity) else { return; };
            if victim.player(host).is_none() { return; }
            let dim = host.dimension().to_owned();
            let Some(level) = host.level(&dim) else { return; };
            if tick_rand(host, level, 10) != 4 { return; }
            let Some(main) = victim.hand_item(host, Hand::Main) else { return; };
            if main.count() <= 0 { return; }
            let mut one = main.clone();
            let _ = one.set_count(1);
            let _ = victim.drop(host, one, true, true);
            if main.count() <= 1 {
                let _ = victim.set_hand_item(host, Hand::Main, None);
            } else {
                let mut left = main.clone();
                let _ = left.set_count(main.count() - 1);
                let _ = victim.set_hand_item(host, Hand::Main, Some(left));
            }
        }
        "rat_sword" => {
            let dim = host.dimension().to_owned();
            let Some(level) = host.level(&dim) else { return; };
            if tick_rand(host, level, 10) != 0 { return; }
            let count = 1 + tick_rand(host, level, 6);
            for _ in 0..count {
                let _ = host.summon(&dim, "orespawn:rat", pos, Compound::new());
            }
        }
        _ => {}
    }
}

#[mod_api::horizon_part]
impl ItemPart for ItemBehavior {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Client(_) => Some(InteractionResult::Success),
            HostSide::Server(host) => server_use_item(host, self.id, event),
        }
    }
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Client(_) => Some(InteractionResult::Success),
            HostSide::Server(host) => server_use_on(host, self.id, event),
        }
    }
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        server_hurt_enemy(host, self.id, event);
    }
}


fn mob_def(name: &str) -> Option<&'static mobs_data::MobDef> {
    mobs_data::MOBS.iter().find(|m| m.name == name)
}

#[derive(Clone, Copy, PartialEq)]
enum TargetRule {
    None,
    Player,
    AllLiving,
    PlayerIronGolem,
    PlayerGolemVillager,
    PlayerVillager,
    AttackSquid,
    Mobzilla,
}

struct NearbyEntity {
    entity: EntityRef,
    pos: [f64; 3],
    kind: String,
    player: bool,
}

fn target_rule(def: &mobs_data::MobDef) -> TargetRule {
    match def.name {
        "caterkiller" | "hercules_beetle" | "the_king" | "the_kraken" | "wtf" | "passivesquid" => TargetRule::AllLiving,
        "mobzilla" => TargetRule::Mobzilla,
        "emperor_scorpion" => TargetRule::PlayerIronGolem,
        "robo_jeffery" => TargetRule::PlayerGolemVillager,
        "bomb_bot" | "robo_gunner" | "robo_pounder" | "robo_sniper" => TargetRule::PlayerVillager,
        "dimetrodon" => TargetRule::AttackSquid,
        "triffid" | "stink_bug" | "irukanji" | "platypus" | "rainbow_ant" => TargetRule::None,
        _ if def.hostile => TargetRule::Player,
        _ => TargetRule::None,
    }
}

fn retaliates(def: &mobs_data::MobDef) -> bool {
    match def.name {
        "the_king" | "mothra" | "bomb_bot" | "red_ant" | "brown_ant" | "termite" => false,
        _ if !def.hostile => false,
        _ => true,
    }
}

fn target_matches(rule: TargetRule, self_id: u32, other: &NearbyEntity) -> bool {
    if other.entity.id() == self_id { return false; }
    match rule {
        TargetRule::None => false,
        TargetRule::Player => other.player,
        TargetRule::AllLiving => true,
        TargetRule::PlayerIronGolem => other.player || other.kind == "minecraft:iron_golem",
        TargetRule::PlayerGolemVillager => other.player || other.kind == "minecraft:iron_golem" || other.kind == "minecraft:villager",
        TargetRule::PlayerVillager => other.player || other.kind == "minecraft:villager",
        TargetRule::AttackSquid => other.kind == "orespawn:attack_squid",
        TargetRule::Mobzilla => other.kind == "orespawn:mobzilla",
    }
}

#[derive(Clone, Copy)]
struct MobSfx {
    ambient: &'static str,
    hurt: &'static str,
    death: &'static str,
}

const fn sfx(ambient: &'static str, hurt: &'static str, death: &'static str) -> MobSfx {
    MobSfx { ambient, hurt, death }
}

fn mob_sfx(name: &str) -> MobSfx {
    const G_HURT: &str = "minecraft:entity.generic.hurt";
    const G_DEATH: &str = "minecraft:entity.generic.death";
    match name {
        "apple_cow" | "golden_apple_cow" | "crystal_apple_cow" | "enchanted_golden_apple_cow" =>
            sfx("minecraft:entity.cow.ambient", "minecraft:entity.cow.hurt", "minecraft:entity.cow.death"),
        "bird" => sfx("minecraft:entity.parrot.ambient", "minecraft:entity.parrot.hurt", "minecraft:entity.parrot.death"),
        "butterfly" => sfx("minecraft:entity.bee.loop", "minecraft:entity.bee.hurt", "minecraft:entity.bee.death"),
        "moth" => sfx("minecraft:entity.bat.ambient", "minecraft:entity.bat.hurt", "minecraft:entity.bat.death"),
        "duck" => sfx("minecraft:entity.chicken.ambient", "minecraft:entity.chicken.hurt", "minecraft:entity.chicken.death"),
        "mad_duck" => sfx("minecraft:entity.chicken.ambient", "minecraft:entity.chicken.hurt", "minecraft:entity.chicken.death"),
        "peacock" => sfx("minecraft:entity.parrot.ambient", "minecraft:entity.parrot.hurt", "minecraft:entity.parrot.death"),
        "platypus" => sfx("minecraft:entity.axolotl.idle_air", "minecraft:entity.axolotl.hurt", "minecraft:entity.axolotl.death"),
        "whale" => sfx("minecraft:entity.dolphin.ambient_water", "minecraft:entity.dolphin.hurt", "minecraft:entity.dolphin.death"),
        "baryonyx" => sfx("minecraft:entity.hoglin.ambient", "minecraft:entity.hoglin.hurt", "minecraft:entity.hoglin.death"),
        "camarasaurus" => sfx("minecraft:entity.cow.ambient", "minecraft:entity.cow.hurt", "minecraft:entity.cow.death"),
        "easter_bunny" => sfx("minecraft:entity.rabbit.ambient", "minecraft:entity.rabbit.hurt", "minecraft:entity.rabbit.death"),
        "stink_bug" => sfx("minecraft:entity.silverfish.ambient", "minecraft:entity.silverfish.hurt", "minecraft:entity.silverfish.death"),
        "irukanji" => sfx("minecraft:entity.squid.ambient", "minecraft:entity.squid.hurt", "minecraft:entity.squid.death"),
        "rainbow_ant" | "red_ant" | "brown_ant" | "termite" | "rat" | "unstable_ant" =>
            sfx("minecraft:entity.silverfish.ambient", "minecraft:entity.silverfish.hurt", "minecraft:entity.silverfish.death"),
        "alien" => sfx("", G_HURT, G_DEATH),
        "dungeon_beast" => sfx("", G_HURT, G_DEATH),
        "basilisc" => sfx("minecraft:entity.spider.ambient", "minecraft:entity.spider.hurt", "minecraft:entity.spider.death"),
        "bomb_bot" => sfx("minecraft:entity.iron_golem.step", G_HURT, G_DEATH),
        "caterkiller" => sfx("minecraft:entity.spider.ambient", G_HURT, G_DEATH),
        "emperor_scorpion" => sfx("minecraft:entity.spider.ambient", "minecraft:entity.spider.hurt", "minecraft:entity.spider.death"),
        "scorpion" | "spit_bug" | "mantis" =>
            sfx("minecraft:entity.spider.ambient", "minecraft:entity.spider.hurt", "minecraft:entity.spider.death"),
        "jumpy_bug" => sfx("minecraft:entity.spider.ambient", G_HURT, G_DEATH),
        "rhyno_beetle" | "hercules_beetle" | "trex" | "nastysaurus" | "rotator" | "mobzilla" =>
            sfx("minecraft:entity.ravager.ambient", "minecraft:entity.ravager.hurt", "minecraft:entity.ravager.death"),
        "ent" | "ent_minion" => sfx("minecraft:entity.iron_golem.step", "minecraft:block.wood.break", "minecraft:entity.zombie.break_wooden_door"),
        "large_worm" => sfx("minecraft:entity.silverfish.ambient", G_HURT, G_DEATH),
        "molenoid" => sfx("minecraft:entity.spider.ambient", G_HURT, G_DEATH),
        "mothra" => sfx("minecraft:entity.phantom.ambient", G_HURT, G_DEATH),
        "nightmare" => sfx("minecraft:entity.zombie_horse.ambient", "minecraft:entity.zombie_horse.hurt", "minecraft:entity.zombie_horse.death"),
        "wasp" => sfx("minecraft:entity.bee.loop_aggressive", "minecraft:entity.bee.hurt", "minecraft:entity.bee.death"),
        "terrible_terror" => sfx("minecraft:entity.parrot.ambient", "minecraft:entity.parrot.hurt", "minecraft:entity.parrot.death"),
        "the_king" => sfx("minecraft:entity.wither.ambient", "minecraft:entity.wither.hurt", "minecraft:entity.wither.death"),
        "the_kraken" => sfx("minecraft:entity.elder_guardian.ambient", "minecraft:entity.elder_guardian.hurt", "minecraft:entity.elder_guardian.death"),
        "robo_gunner" | "robo_pounder" | "robo_jeffery" =>
            sfx("minecraft:entity.iron_golem.step", "minecraft:entity.iron_golem.hurt", "minecraft:entity.iron_golem.death"),
        "robo_sniper" => sfx("minecraft:entity.skeleton.ambient", "minecraft:entity.iron_golem.hurt", "minecraft:entity.iron_golem.death"),
        "sea_monster" | "sea_viper" | "water_dragon" =>
            sfx("minecraft:entity.guardian.ambient", "minecraft:entity.guardian.hurt", "minecraft:entity.guardian.death"),
        "attack_squid" => sfx("minecraft:entity.squid.ambient", "minecraft:entity.squid.hurt", "minecraft:entity.squid.death"),
        "rainbow_crab" => sfx("minecraft:entity.axolotl.idle_water", "minecraft:entity.axolotl.hurt", "minecraft:entity.axolotl.death"),
        "vortex" => sfx("minecraft:entity.vex.ambient", "minecraft:entity.vex.hurt", "minecraft:entity.vex.death"),
        "dimetrodon" => sfx("minecraft:entity.hoglin.ambient", "minecraft:entity.hoglin.hurt", "minecraft:entity.hoglin.death"),
        "triffid" => sfx("", G_HURT, G_DEATH),
        "wtf" => sfx("", G_HURT, G_DEATH),
        _ => sfx("", G_HURT, G_DEATH),
    }
}

#[derive(Clone)]
struct MobRuntime {
    last_seen: i64,
    dim: String,
    last_pos: [f64; 3],
    last_health: f32,
    next_ambient: i64,
    fuse: i32,
    hostile: bool,
    sfx: MobSfx,
}

static MOB_RUNTIME: OnceLock<Mutex<HashMap<u32, MobRuntime>>> = OnceLock::new();

fn play_mob(host: &mut dyn ServerHost, e: EntityRef, sound: &str, volume: f32, pitch: f32) {
    if !sound.is_empty() {
        let _ = e.play_sound(host, sound, volume, pitch);
    }
}

fn tick_orespawn_ai(host: &mut dyn ServerHost) {
    let t = AI_TICK.load(Ordering::Relaxed) as i64;
    let runtime_cell = MOB_RUNTIME.get_or_init(|| Mutex::new(HashMap::new()));
    let mut runtime = runtime_cell.lock().unwrap_or_else(|e| e.into_inner());
    let mut seen_all: Vec<u32> = Vec::new();
    let levels = host.levels().list_levels();
    for level in levels {
        let Some(dim) = level.dimension().id(host) else { continue; };
        let Some(players) = level.online_players(host) else { continue; };
        if players.is_empty() { continue; }
        let mut seen: Vec<u32> = Vec::new();
        let mut nearby: Vec<NearbyEntity> = Vec::new();
        let mut found: Vec<(EntityRef, &'static mobs_data::MobDef)> = Vec::new();
        for p in &players {
            let pe = p.entity();
            let pid = pe.id();
            if seen.contains(&pid) { continue; }
            if !pe.is_alive(host).unwrap_or(false) || host.living(pe).is_none() { continue; }
            let Some(pp) = pe.position(host) else { continue; };
            seen.push(pid);
            let kind = pe.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
            nearby.push(NearbyEntity { entity: pe, pos: pp, kind, player: true });
        }
        for p in &players {
            let Some(pp) = p.entity().position(host) else { continue; };
            let Some(es) = level.entities_in(host,
                [pp[0] - 48.0, pp[1] - 28.0, pp[2] - 48.0],
                [pp[0] + 48.0, pp[1] + 36.0, pp[2] + 48.0]) else { continue; };
            for e in es {
                let id = e.id();
                if seen.contains(&id) { continue; }
                if !e.is_alive(host).unwrap_or(false) || host.living(e).is_none() { continue; }
                let Some(ep) = e.position(host) else { continue; };
                seen.push(id);
                let kind = e.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
                let player = host.living(e).and_then(|l| l.player(host)).is_some();
                if let Some(base) = kind.strip_prefix("orespawn:") {
                    if let Some(def) = mob_def(base) { found.push((e, def)); }
                }
                nearby.push(NearbyEntity { entity: e, pos: ep, kind, player });
            }
        }
        for (e, def) in found {
            let Some(ep) = e.position(host) else { continue; };
            let Some(mob) = host.mob(e) else { continue; };
            if !e.is_alive(host).unwrap_or(false) { continue; }
            let id = e.id();
            seen_all.push(id);
            let sfx = mob_sfx(def.name);
            let health = host.living(e).and_then(|l| l.health(host)).unwrap_or(1.0);
            let st = runtime.entry(id).or_insert(MobRuntime {
                last_seen: t,
                dim: dim.clone(),
                last_pos: ep,
                last_health: health,
                next_ambient: t + 40 + (id % 80) as i64,
                fuse: 0,
                hostile: def.hostile,
                sfx,
            });
            st.last_seen = t;
            st.dim = dim.clone();
            st.last_pos = ep;
            st.hostile = def.hostile;
            st.sfx = sfx;
            let hurt_now = health < st.last_health - 0.05;
            st.last_health = health;
            if hurt_now {
                play_mob(host, e, sfx.hurt, 0.9, 0.9 + (id % 5) as f32 * 0.04);
                original::on_mob_hurt(host, level, e, def.name, ep);
            }
            if !sfx.ambient.is_empty() && t >= st.next_ambient {
                play_mob(host, e, sfx.ambient, 0.65, 0.9 + (id % 5) as f32 * 0.04);
                st.next_ambient = t + 150 + (id % 90) as i64;
            }
            if st.fuse > 0 {
                st.fuse -= 2;
                if st.fuse <= 0 {
                    let radius = if def.name == "bomb_bot" { 2.2 } else { 1.4 };
                    explode(host, level, ep, Some(e), radius, false, true);
                    let _ = e.discard(host);
                    continue;
                }
                continue;
            }
            let rule = target_rule(def);
            let mut target: Option<(EntityRef, [f64; 3], f64)> = None;
            if retaliates(def) {
                if let Some(l) = host.living(e) {
                    if let Some(att) = l.last_attacker(host) {
                        if att.id() != id && att.is_alive(host).unwrap_or(false) && host.living(att).is_some() {
                            if let Some(ap) = att.position(host) {
                                let dx = ap[0] - ep[0]; let dy = ap[1] - ep[1]; let dz = ap[2] - ep[2];
                                target = Some((att, ap, dx * dx + dy * dy + dz * dz));
                            }
                        }
                    }
                }
            }
            if target.is_none() && rule != TargetRule::None {
                for c in &nearby {
                    if !target_matches(rule, id, c) { continue; }
                    let dx = c.pos[0] - ep[0]; let dy = c.pos[1] - ep[1]; let dz = c.pos[2] - ep[2];
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 <= 36.0 * 36.0 && target.as_ref().map_or(true, |x| d2 < x.2) {
                        target = Some((c.entity, c.pos, d2));
                    }
                }
            }
            let tl = target.as_ref().and_then(|(te, _, _)| host.living(*te));
            let _ = mob.set_target(host, tl);
            original::on_mob_tick(host, level, &dim, e, def.name, ep);
            if !e.is_alive(host).unwrap_or(false) { continue; }
            if original::should_skip_ai_movement(host, id, def.name) { continue; }
            if st.fuse > 0 { continue; }
            if let Some((te, tp, d2)) = target {
                let d = d2.sqrt();
                let _ = mob.look_at(host, [tp[0], tp[1] + 1.2, tp[2]]);
                if d <= 3.0 {
                    let _ = mob.set_wanted_position(host, ep, 0.0);
                    if ((t + id as i64) % 15) == 0 {
                        let dmg = if def.damage > 0.0 { def.damage } else { 3.0 };
                        let _ = te.hurt(host, "minecraft:mob_attack", dmg, Some(e), Some(e));
                    }
                } else if def.speed > 0.0 {
                    let spd = (def.speed as f64 * 1.8).clamp(0.2, 1.3);
                    if ((t + id as i64) % 5) == 0 {
                        let _ = mob.move_to(host, tp, spd);
                    } else {
                        let _ = mob.set_wanted_position(host, tp, spd);
                    }
                }
            } else if def.speed > 0.0 && ((t / 2 + id as i64) % 45) == 0 {
                let ang = ((t / 3 + id as i64 * 7) as f64) * 1.618;
                let r = 5.0 + (id % 4) as f64;
                let w = [ep[0] + ang.cos() * r, ep[1], ep[2] + ang.sin() * r];
                let spd = (def.speed as f64 * 0.8).clamp(0.12, 0.65);
                let _ = mob.move_to(host, w, spd);
            }
        }
    }
    let mut dead: Vec<(String, MobRuntime)> = Vec::new();
    runtime.retain(|id, st| {
        if seen_all.contains(id) { true } else { dead.push((st.dim.clone(), st.clone())); false }
    });
    for (dim, st) in dead {
        if let Some(level) = host.level(&dim) {
            if !st.sfx.death.is_empty() {
                let _ = level.play_sound(host, st.sfx.death, st.last_pos,
                    if st.hostile { SoundSource::Hostile } else { SoundSource::Neutral }, 0.9, 0.95);
            }
        }
    }
}

struct PendingArrival {
    name: String,
    dim: &'static str,
    x: f64,
    z: f64,
    ticks: i32,
}

static PENDING_ARRIVALS: OnceLock<Mutex<Vec<PendingArrival>>> = OnceLock::new();

fn find_ground_y(level: LevelRef, host: &dyn ServerHost, x: i32, z: i32, from_y: i32) -> Option<i32> {
    let mut y = from_y.clamp(-60, 319);
    while y > -64 {
        let state = level.block_state(host, [x, y, z])?;
        if !host.block_states().is_air(state).unwrap_or(true) {
            let a1 = level.block_state(host, [x, y + 1, z])
                .map(|s| host.block_states().is_air(s).unwrap_or(false)).unwrap_or(false);
            let a2 = level.block_state(host, [x, y + 2, z])
                .map(|s| host.block_states().is_air(s).unwrap_or(false)).unwrap_or(false);
            if a1 && a2 { return Some(y + 1); }
        }
        y -= 1;
    }
    None
}

fn process_arrivals(host: &mut dyn ServerHost) {
    let cell = PENDING_ARRIVALS.get_or_init(|| Mutex::new(Vec::new()));
    let mut arrivals = {
        let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *guard)
    };
    let mut keep = Vec::new();
    for mut a in arrivals.drain(..) {
        a.ticks -= 1;
        if a.ticks <= 0 { continue; }
        let Some(player) = host.players().player_by_name(&a.name) else { continue; };
        let Some(level) = player.level(host) else { keep.push(a); continue; };
        let dim_now = level.dimension().id(host).unwrap_or_default();
        if dim_now != a.dim { keep.push(a); continue; }
        if player.entity().position(host).is_none() { keep.push(a); continue; }
        let from_y = 319;
        let Some(gy) = find_ground_y(level, host, a.x.floor() as i32, a.z.floor() as i32, from_y) else { keep.push(a); continue; };
        if !player.entity().teleport_to(host, [a.x, gy as f64, a.z], None) {
            keep.push(a);
            continue;
        }
        if let Some(l) = host.living(player.entity()) {
            let _ = add_effect(host, l, "minecraft:slow_falling", 80, 0, false, false);
        }
    }
    let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
    guard.extend(keep);
}

fn resolve_click_player(host: &mut dyn ServerHost, event: &EntityInteractEvent<'_>) -> Option<PlayerRef> {
    if let Some(p) = host.acting_player() { return Some(p); }
    let mob = u32::try_from(event.entity).ok().and_then(|id| host.entity(id))?;
    let mob_pos = mob.position(host)?;
    let mut best: Option<(PlayerRef, f64)> = None;
    for p in host.players().server_players() {
        let Some(level) = p.level(host) else { continue; };
        if level.dimension().id(host).as_deref() != Some(event.dimension) { continue; }
        let Some(pp) = p.entity().position(host) else { continue; };
        let dx = pp[0] - mob_pos[0];
        let dy = pp[1] - mob_pos[1];
        let dz = pp[2] - mob_pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 <= 100.0 && best.as_ref().map_or(true, |b| d2 < b.1) { best = Some((p, d2)); }
    }
    best.map(|b| b.0)
}

fn ant_teleport(host: &mut dyn ServerHost, player: PlayerRef, hint_dim: &str, dest_in_overworld: &'static str) -> bool {
    let pe = player.entity();
    let Some(pp) = pe.position(host) else { return false; };
    let Some(name) = player.name(host) else { return false; };
    let dim = player.dimension(host).map(|d| d.to_string()).unwrap_or_else(|| hint_dim.to_owned());
    let dest = if dim == "minecraft:overworld" { dest_in_overworld } else { "minecraft:overworld" };
    let cell = PENDING_ARRIVALS.get_or_init(|| Mutex::new(Vec::new()));
    {
        let guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        if guard.iter().any(|a| a.name == name) { return false; }
    }
    if let Some(l) = host.living(pe) {
        let _ = add_effect(host, l, "minecraft:slow_falling", 1200, 0, false, false);
    }
    if !pe.teleport_to_level(host, dest, [pp[0], pp[1].clamp(-63.0, 300.0), pp[2]], None) { return false; }
    let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
    guard.push(PendingArrival {
        name,
        dim: dest,
        x: pp[0],
        z: pp[2],
        ticks: 200,
    });
    true
}

fn raise_to_surface(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(pos) = entity.position(host) else { return; };
    let Some(level) = entity.level(host) else { return; };
    let Some(gy) = find_ground_y(level, host, pos[0].floor() as i32, pos[2].floor() as i32, 319) else { return; };
    let _ = entity.teleport_to(host, [pos[0], gy as f64, pos[2]], None);
}


/// Original Craziness Awakened applies these enchantments to the ItemStack at
/// runtime (inventory tick / craft event), not only as item defaults. NCLR
/// reads stack enchantments from the stack component, so enforce them here.
fn auto_enchant_table(id: &str) -> Option<&'static [(&'static str, u32)]> {
    const ULTIMATE_ARMOR: &[(&str, u32)] = &[
        ("minecraft:protection", 5),
        ("minecraft:blast_protection", 5),
        ("minecraft:projectile_protection", 5),
        ("minecraft:fire_protection", 5),
    ];
    const MOTHRA_ARMOR: &[(&str, u32)] = &[
        ("minecraft:protection", 4),
        ("minecraft:blast_protection", 4),
        ("minecraft:projectile_protection", 4),
        ("minecraft:fire_protection", 4),
    ];
    const RHYNO_ARMOR: &[(&str, u32)] = &[
        ("minecraft:protection", 7),
        ("minecraft:blast_protection", 7),
        ("minecraft:projectile_protection", 7),
        ("minecraft:fire_protection", 7),
    ];
    const ROYAL_ARMOR: &[(&str, u32)] = &[
        ("minecraft:protection", 10),
        ("minecraft:blast_protection", 10),
        ("minecraft:projectile_protection", 10),
        ("minecraft:fire_protection", 10),
    ];
    match id {
        "orespawn:ultimate_sword" => Some(&[
            ("minecraft:looting", 5),
            ("minecraft:fire_aspect", 3),
            ("minecraft:sharpness", 5),
            ("minecraft:knockback", 3),
            ("minecraft:smite", 5),
            ("minecraft:bane_of_arthropods", 5),
        ]),
        "orespawn:ultimate_pickaxe" => Some(&[
            ("minecraft:efficiency", 5),
            ("minecraft:fortune", 3),
        ]),
        "orespawn:ultimate_axe" => Some(&[("minecraft:efficiency", 5)]),
        "orespawn:ultimate_shovel" => Some(&[("minecraft:efficiency", 5)]),
        "orespawn:ultimate_battle_axe" => Some(&[
            ("minecraft:looting", 3),
            ("minecraft:fire_aspect", 1),
        ]),
        "orespawn:ultimate_bow" => Some(&[
            ("minecraft:infinity", 1),
            ("minecraft:flame", 1),
            ("minecraft:power", 5),
            ("minecraft:punch", 5),
        ]),
        "orespawn:ultimate_fishing_rod" => Some(&[
            ("minecraft:luck_of_the_sea", 3),
            ("minecraft:lure", 3),
            ("minecraft:unbreaking", 3),
        ]),
        "orespawn:ultimate_armor_helmet"
        | "orespawn:ultimate_armor_chestplate"
        | "orespawn:ultimate_armor_leggings"
        | "orespawn:ultimate_armor_boots" => Some(ULTIMATE_ARMOR),
        "orespawn:mothra_scale_boots" => Some(&[
            ("minecraft:protection", 4),
            ("minecraft:blast_protection", 4),
            ("minecraft:projectile_protection", 4),
            ("minecraft:fire_protection", 4),
            ("minecraft:feather_falling", 4),
        ]),
        "orespawn:mothra_scale_helmet"
        | "orespawn:mothra_scale_chestplate"
        | "orespawn:mothra_scale_leggings" => Some(MOTHRA_ARMOR),
        "orespawn:lavaa_eel_helmet"
        | "orespawn:lavaa_eel_chestplate"
        | "orespawn:lavaa_eel_leggings"
        | "orespawn:lavaa_eel_boots" => Some(&[
            ("minecraft:protection", 3),
            ("minecraft:blast_protection", 3),
            ("minecraft:projectile_protection", 3),
            ("minecraft:fire_protection", 10),
        ]),
        "orespawn:rhyno_helmet"
        | "orespawn:rhyno_chestplate"
        | "orespawn:rhyno_leggings"
        | "orespawn:rhyno_boots" => Some(RHYNO_ARMOR),
        "orespawn:royal_guardian_boots" => Some(&[
            ("minecraft:protection", 10),
            ("minecraft:blast_protection", 10),
            ("minecraft:projectile_protection", 10),
            ("minecraft:fire_protection", 10),
            ("minecraft:feather_falling", 10),
            ("minecraft:soul_speed", 5),
        ]),
        "orespawn:royal_guardian_helmet" => Some(&[
            ("minecraft:protection", 10),
            ("minecraft:blast_protection", 10),
            ("minecraft:projectile_protection", 10),
            ("minecraft:fire_protection", 10),
            ("minecraft:respiration", 3),
            ("minecraft:aqua_affinity", 3),
        ]),
        "orespawn:royal_guardian_leggings" => Some(&[
            ("minecraft:protection", 10),
            ("minecraft:blast_protection", 10),
            ("minecraft:projectile_protection", 10),
            ("minecraft:fire_protection", 10),
            ("minecraft:swift_sneak", 10),
        ]),
        "orespawn:royal_guardian_chestplate" => Some(ROYAL_ARMOR),
        "orespawn:mobzillas_helmet"
        | "orespawn:mobzillas_chestplate"
        | "orespawn:mobzillas_leggings"
        | "orespawn:mobzillas_boots" => Some(&[("minecraft:protection", 10)]),
        "orespawn:nightmare_sword" => Some(&[
            ("minecraft:sharpness", 3),
            ("minecraft:fire_aspect", 10),
            ("minecraft:sweeping_edge", 3),
        ]),
        "orespawn:prismatic_reaper" => Some(&[("minecraft:sweeping_edge", 5)]),
        "orespawn:bighamy" => Some(&[("minecraft:knockback", 5)]),
        "orespawn:emeralds_pickaxe" => Some(&[("minecraft:silk_touch", 1)]),
        _ => None,
    }
}

fn enforce_auto_enchant(host: &mut dyn ServerHost) {
    for player in host.players().server_players() {
        let Some(slots) = player.inventory_slots(host) else { continue; };
        for (slot, stack) in slots {
            if stack.count() == 0 { continue; }
            let item_id = stack.item().id(host);
            let Some(table) = auto_enchant_table(&item_id) else { continue; };
            let mut merged: Vec<(String, u32)> = stack.enchantments().into_iter().collect();
            let mut changed = false;
            for &(id, level) in table {
                if let Some(existing) = merged.iter_mut().find(|(k, _)| k == id) {
                    if existing.1 < level { existing.1 = level; changed = true; }
                } else {
                    merged.push((id.to_owned(), level));
                    changed = true;
                }
            }
            if !changed { continue; }
            let levels: Compound = merged.into_iter()
                .map(|(k, v)| (k.as_str().into(), Tag::Int(v as i32)))
                .collect();
            let mut patch = Compound::new();
            patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
            let mut next = stack;
            if next.apply_components(&patch).is_ok() {
                let _ = player.set_inventory_slot(host, slot, Some(next));
            }
        }
    }
}

#[derive(Default)]
struct OreSpawnMod;

#[mod_api::horizon_mod]
impl Hooks for OreSpawnMod {
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind.starts_with("orespawn:") {
            if let Some(e) = host.entity(event.entity) {
                if let Some(mob) = host.mob(e) {
                    let _ = mob.set_no_ai(host, true);
                    let _ = mob.set_navigation_ticks(host, true);
                    let _ = mob.set_persistence_required(host);
                }
            }
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickStart { world_running } = event.phase else { return; };
        if !world_running { return; }
        process_arrivals(host);
        original::server_tick(host);
        let n = AI_TICK.fetch_add(1, Ordering::Relaxed);
        if n % 5 == 0 { enforce_auto_enchant(host); }
        tick_orespawn_ai(host);
    }

    fn mob_died(&self, host: &mut dyn ServerHost, event: &mut MobDiedEvent<'_>) {
        original::on_mob_died(host, event);
    }

    fn hears_projectile_impacts(&self, _host: &dyn Host, event: &mut HearsProjectileImpactsEvent) {
        event.hears = true;
    }

    fn projectile_impact(&self, host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) -> Flow {
        original::on_projectile_impact(host, event);
        Flow::Continue
    }

    fn mob_spawn_placement_check(&self, host: &dyn Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
        original::mob_spawn_placement_check(host, event);
    }

    fn living_incoming_damage(&self, _level: &mut dyn LevelRandomHost, event: &mut LivingIncomingDamageEvent<'_>) -> Flow {
        if original::living_incoming_damage_cancel(event.kind, event.source.damage_type) {
            event.cancelled = true;
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        geo_render::register_all(event);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_dimension("utopia", DimensionSettings {
            min_y: -64,
            height: 384,
            logical_height: 384,
            has_skylight: true,
            has_ceiling: false,
            generator: "minecraft:noise".into(),
            noise_settings: "orespawn:utopia".into(),
            biome: "orespawn:utopia_dimension".into(),
            sea_level: None,
            has_fixed_time: false,
            has_ender_dragon_fight: false,
            coordinate_scale: 1.0,
            ambient_light: 0.0,
            infiniburn: "#minecraft:infiniburn_overworld".into(),
            monster_spawn_light_level: (0, 7),
            monster_spawn_block_light_limit: 0,
            skybox: "overworld".into(),
            cardinal_light: "default".into(),
            water_evaporates: false,
            fast_lava: false,
            respawn_anchor_works: true,
            nether_portal_spawns_piglin: true,
            piglins_zombify: true,
            snow_golem_melts: false,
            can_start_raid: true,
            sky_light_level: 15.0,
            bed_can_sleep: "when_dark".into(),
            bed_can_set_spawn: "always".into(),
            bed_destroy_on_use: false,
            bed_destroy_on_leave: false,
            day_cycle: "overworld".into(),
            sky_color: Some("#79a6ff".into()),
            fog_color: Some("#c0d8ff".into()),
            cloud_height: Some(192.0),
            ..Default::default()
        });
        r.register_dimension("miners_paradis", DimensionSettings {
            min_y: -64,
            height: 384,
            logical_height: 384,
            has_skylight: true,
            has_ceiling: false,
            generator: "minecraft:noise".into(),
            noise_settings: "orespawn:miners_paradis".into(),
            biome: "orespawn:mining_dimension".into(),
            sea_level: None,
            has_fixed_time: false,
            has_ender_dragon_fight: false,
            coordinate_scale: 1.0,
            ambient_light: 0.0,
            infiniburn: "#minecraft:infiniburn_overworld".into(),
            monster_spawn_light_level: (0, 7),
            monster_spawn_block_light_limit: 0,
            skybox: "overworld".into(),
            cardinal_light: "default".into(),
            water_evaporates: false,
            fast_lava: false,
            respawn_anchor_works: true,
            nether_portal_spawns_piglin: true,
            piglins_zombify: true,
            snow_golem_melts: false,
            can_start_raid: true,
            sky_light_level: 15.0,
            bed_can_sleep: "when_dark".into(),
            bed_can_set_spawn: "always".into(),
            bed_destroy_on_use: false,
            bed_destroy_on_leave: false,
            day_cycle: "overworld".into(),
            sky_color: Some("#79a6ff".into()),
            fog_color: Some("#c0d8ff".into()),
            cloud_height: Some(192.0),
            ..Default::default()
        });
        r.register_dimension("vildimension", DimensionSettings {
            min_y: -64,
            height: 384,
            logical_height: 384,
            has_skylight: true,
            has_ceiling: false,
            generator: "minecraft:noise".into(),
            noise_settings: "orespawn:vildimension".into(),
            biome: "orespawn:village_dimension".into(),
            sea_level: None,
            has_fixed_time: false,
            has_ender_dragon_fight: false,
            coordinate_scale: 1.0,
            ambient_light: 0.0,
            infiniburn: "#minecraft:infiniburn_overworld".into(),
            monster_spawn_light_level: (0, 7),
            monster_spawn_block_light_limit: 0,
            skybox: "overworld".into(),
            cardinal_light: "default".into(),
            water_evaporates: false,
            fast_lava: false,
            respawn_anchor_works: true,
            nether_portal_spawns_piglin: false,
            piglins_zombify: false,
            snow_golem_melts: false,
            can_start_raid: false,
            sky_light_level: 15.0,
            bed_can_sleep: "when_dark".into(),
            bed_can_set_spawn: "always".into(),
            bed_destroy_on_use: false,
            bed_destroy_on_leave: false,
            day_cycle: "overworld".into(),
            sky_color: Some("#dcf6f4".into()),
            fog_color: Some("#c0d8ff".into()),
            cloud_height: Some(192.0),
            ..Default::default()
        });
        r.register_dimension("crystal_dimension", DimensionSettings {
            min_y: -64,
            height: 384,
            logical_height: 384,
            has_skylight: true,
            has_ceiling: false,
            generator: "minecraft:noise".into(),
            noise_settings: "orespawn:crystal_dimension".into(),
            biome: "orespawn:crystal_plains".into(),
            sea_level: None,
            has_fixed_time: false,
            has_ender_dragon_fight: false,
            coordinate_scale: 1.0,
            ambient_light: 0.0,
            infiniburn: "#minecraft:infiniburn_overworld".into(),
            monster_spawn_light_level: (0, 7),
            monster_spawn_block_light_limit: 0,
            skybox: "overworld".into(),
            cardinal_light: "default".into(),
            water_evaporates: false,
            fast_lava: false,
            respawn_anchor_works: true,
            nether_portal_spawns_piglin: false,
            piglins_zombify: false,
            snow_golem_melts: false,
            can_start_raid: false,
            sky_light_level: 15.0,
            bed_can_sleep: "when_dark".into(),
            bed_can_set_spawn: "always".into(),
            bed_destroy_on_use: false,
            bed_destroy_on_leave: false,
            day_cycle: "overworld".into(),
            sky_color: Some("#79a6ff".into()),
            fog_color: Some("#c0d8ff".into()),
            cloud_height: Some(192.0),
            ..Default::default()
        });
        r.register_dimension("danger", DimensionSettings {
            min_y: -64,
            height: 384,
            logical_height: 384,
            has_skylight: false,
            has_ceiling: false,
            generator: "minecraft:noise".into(),
            noise_settings: "orespawn:danger".into(),
            biome: "orespawn:danger_dimension".into(),
            sea_level: None,
            has_fixed_time: true,
            has_ender_dragon_fight: false,
            coordinate_scale: 1.0,
            ambient_light: 0.3,
            infiniburn: "#minecraft:infiniburn_overworld".into(),
            monster_spawn_light_level: (0, 7),
            monster_spawn_block_light_limit: 0,
            skybox: "none".into(),
            cardinal_light: "default".into(),
            water_evaporates: false,
            fast_lava: false,
            respawn_anchor_works: true,
            nether_portal_spawns_piglin: false,
            piglins_zombify: false,
            snow_golem_melts: false,
            can_start_raid: true,
            sky_light_level: 15.0,
            bed_can_sleep: "when_dark".into(),
            bed_can_set_spawn: "always".into(),
            bed_destroy_on_use: false,
            bed_destroy_on_leave: false,
            day_cycle: "none".into(),
            ..Default::default()
        });
        for id in [
            "thunder_staff", "kraken_staff", "raygun", "ultimate_ray_gun", "laser_charge",
            "waterchargepoj", "squid_zooka", "dynamite", "normal_rock", "explodingrockk",
            "wither_rockk", "ultimate_bow", "ultimate_trident", "skate_string_bow", "robo_rifle",
            "icicle_launcher", "emperor_scorpion_blow_dart", "impact", "zeus_beetle_hammer",
            "duct_tape", "download_gift", "experience_catcher", "sifter", "miners_dream",
            "creep_reppelent", "krakk_repllent", "extreme_torch", "strawberry_plant",
            "instantaneous_shelter", "placeable_island", "experience_tree_seed",
            "instantaneous_garden", "omgdontdoit",
            "chainsaw", "attitude_adjuster", "poison_sword", "dfbdfbhfdbergh",
            "creeper_launcher", "crystal_error_sword", "experience_sword", "worm_dagger", "rat_sword",
        ] {
            let item = r.item_key(("orespawn:".to_owned() + id).as_str());
            r.item_part(item, ItemBehavior { id });
        }
    }

    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        let dest_in_overworld = match event.kind {
            "orespawn:brown_ant" => "orespawn:utopia",
            "orespawn:red_ant" => "orespawn:miners_paradis",
            "orespawn:rainbow_ant" => "orespawn:vildimension",
            "orespawn:termite" => "orespawn:crystal_dimension",
            "orespawn:unstable_ant" => "orespawn:danger",
            _ => return None,
        };
        let is_brown_ant = event.kind == "orespawn:brown_ant";
        match host {
            HostSide::Server(host) => {
                let player = resolve_click_player(host, event)?;
                let ant = u32::try_from(event.entity).ok().and_then(|id| host.entity(id));
                let leaving_non_overworld = event.dimension != "minecraft:overworld";
                if ant_teleport(host, player, event.dimension, dest_in_overworld) {
                    if is_brown_ant && leaving_non_overworld {
                        if let Some(ant) = ant { raise_to_surface(host, ant); }
                    }
                    Some(InteractionResult::SuccessServer)
                } else {
                    None
                }
            }
            HostSide::Client(_) => Some(InteractionResult::Success),
        }
    }

    fn living_entity_use_item_finish(&self, host: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
        let HostSide::Server(host) = host else { return; };
        let Some(eid) = event.entity.and_then(|e| u32::try_from(e).ok()) else { return; };
        let Some(entity) = host.entity(eid) else { return; };
        let Some(living) = host.living(entity) else { return; };
        let full = event.stack.item().id(host);
        let Some(id) = full.strip_prefix("orespawn:") else { return; };
        let mut clear = false;
        match id {
            "apple_milk" | "golden_apple_milk" | "enchanted_golden_apple_milk" | "crystal_apple_milk" | "corrupted_berries" => { clear = true; }
            _ => {}
        }
        if clear { living.remove_all_effects(host); }
        match id {
            "apple_milk" => { add_effect(host, living, "minecraft:strength", 120, 2, true, true); }
            "golden_apple_milk" => {
                add_effect(host, living, "minecraft:strength", 120, 2, true, true);
                add_effect(host, living, "minecraft:regeneration", 120, 2, true, true);
            }
            "enchanted_golden_apple_milk" => {
                add_effect(host, living, "minecraft:strength", 120, 2, true, true);
                add_effect(host, living, "minecraft:regeneration", 120, 2, true, true);
                add_effect(host, living, "minecraft:resistance", 120, 2, true, true);
            }
            "crystal_apple_milk" => { add_effect(host, living, "minecraft:strength", 120, 5, true, true); }
            "crystal_apple" => {
                add_effect(host, living, "minecraft:strength", 400, 2, true, true);
                add_effect(host, living, "minecraft:regeneration", 400, 1, true, true);
            }
            "cooked_bacon" => { add_effect(host, living, "minecraft:strength", 100, 1, true, true); }
            "cooked_blue_fish" => { add_effect(host, living, "minecraft:conduit_power", 450, 1, true, true); }
            "cooked_gold_fish" => { add_effect(host, living, "minecraft:absorption", 540, 2, true, true); }
            "cooked_wood_fish" => { add_effect(host, living, "minecraft:invisibility", 450, 1, true, true); }
            "cooked_rock_fish" => { add_effect(host, living, "minecraft:haste", 450, 3, true, true); }
            "cooked_pink_fish" => { add_effect(host, living, "minecraft:regeneration", 450, 0, true, true); }
            "cooked_green_fish" => { add_effect(host, living, "minecraft:luck", 450, 3, true, true); }
            "cooked_spark_fish" => { add_effect(host, living, "minecraft:strength", 450, 2, true, true); }
            "cooked_lava_eel" => { add_effect(host, living, "minecraft:fire_resistance", 450, 1, true, true); }
            "tropical_coconut_drink" => { add_effect(host, living, "minecraft:speed", 600, 3, true, true); }
            _ => {}
        }
    }
}
