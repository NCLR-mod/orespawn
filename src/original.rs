//! 1:1 port of Craziness Awakened (OreSpawn) 5.1.1 entity procedures.
#![allow(unused_variables, dead_code, clippy::too_many_arguments)]
use super::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

static ORIG_TICK: AtomicI64 = AtomicI64::new(0);
static RNG: AtomicU64 = AtomicU64::new(0x9E3779B97F4A7C15);

pub fn rand_u64() -> u64 {
    let mut x = RNG.fetch_add(0x9E3779B97F4A7C15, Ordering::Relaxed);
    x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
    x.wrapping_mul(0x2545F4914F6CDD1D)
}
pub fn rand_f64() -> f64 { (rand_u64() >> 11) as f64 / ((1u64 << 53) as f64) }
pub fn rand_range_i32(a: i32, b: i32) -> i32 {
    if b <= a { return a; }
    a + (rand_u64() % ((b - a + 1) as u64)) as i32
}
pub fn rand_range_f64(a: f64, b: f64) -> f64 { a + rand_f64() * (b - a) }

pub fn block_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> String {
    level.block_state(host, pos).map(|s| s.block().id(host)).unwrap_or_default()
}
pub fn is_liquid_id(id: &str) -> bool { matches!(id, "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column") }
pub fn is_air_id(id: &str) -> bool { matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") }

pub fn random_item_id(host: &mut dyn ServerHost) -> String {
    const ITEMS: &[&str] = &[
        "minecraft:stone", "minecraft:dirt", "minecraft:iron_ingot", "minecraft:gold_ingot", "minecraft:diamond",
        "minecraft:emerald", "minecraft:coal", "minecraft:redstone", "minecraft:lapis_lazuli", "minecraft:copper_ingot",
        "minecraft:apple", "minecraft:bread", "minecraft:arrow", "minecraft:cobblestone", "minecraft:oak_log",
        "minecraft:netherite_ingot", "minecraft:stick", "minecraft:string", "minecraft:feather", "minecraft:bone",
    ];
    if rand_u64() % 3 != 0 {
        return ITEMS[(rand_u64() as usize) % ITEMS.len()].to_string();
    }
    let keys = crate::ITEM_IDS;
    if keys.is_empty() { return ITEMS[0].to_string(); }
    let raw = keys[(rand_u64() as usize) % keys.len()];
    format!("orespawn:{raw}")
}

fn dropped_id(item: &str) -> String {
    item.to_string()
}

pub fn drop_item(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], id: &str, count: u32, delay: u32) {
    let id = dropped_id(id);
    let Some(key) = Identifier::parse(&id).ok().and_then(|i| host.item_key(&i)) else { return; };
    let Some(stack) = ItemStack::new(key, count) else { return; };
    let _ = level.spawn_item(host, pos[0], pos[1], pos[2], stack, delay);
}

#[derive(Clone)]
struct ProjMeta { damage: f64, kb: i32, pierce: i32, fire: i32, owner: u32, kind: String }
static PROJ_META: OnceLock<Mutex<HashMap<u32, ProjMeta>>> = OnceLock::new();
fn proj_meta() -> &'static Mutex<HashMap<u32, ProjMeta>> { PROJ_META.get_or_init(|| Mutex::new(HashMap::new())) }

pub fn projectile_item(kind: &str) -> &'static str {
    match kind.rsplit(':').next().unwrap_or(kind) {
        "ultimate_bow_projectile" => "orespawn:ultimate_bow",
        "dynamites" => "orespawn:dynamite",
        "mothraf_ireabl" => "orespawn:moth_scale",
        "mobzillaball" => "orespawn:ultimate_ingot",
        "robo_sniper_laser_charge" => "orespawn:laser_charge",
        "water_charge" => "orespawn:waterchargepoj",
        "squidcghar" => "orespawn:squid_zooka",
        "robogunnercharge" => "orespawn:laser_charge",
        "kraklightning" => "orespawn:thunder_staff",
        "rayray" => "orespawn:raygun",
        "arrow" | "nnh" | "irukandji_arrow" => "orespawn:irukanji_arrow",
        "king_proj" => "orespawn:thunder_staff",
        "cicle" => "orespawn:icicle",
        "thunder" => "orespawn:thunder_staff",
        "ult_trident" => "orespawn:ultimate_trident",
        "rockkk" => "orespawn:normal_rock",
        "witherrockkk" => "orespawn:wither_rockk",
        "explode_rock" => "orespawn:explodingrockk",
        "explode" => "orespawn:dynamite",
        "cobweb_bullet" | "molenoid_bullet" => "orespawn:normal_rock",
        "spit" => "orespawn:spit_bug_spawn_egg",
        "robo_rifle_bullet" => "orespawn:laser_charge",
        "stinger" => "orespawn:stinger_dart",
        "ultimate_ray" => "orespawn:ultimate_ray_gun",
        "krakens_thunder" => "orespawn:thunder_staff",
        _ => "minecraft:egg",
    }
}

pub fn spawn_shot(
    host: &mut dyn ServerHost, dim: &str, shooter: Option<EntityRef>, owner: Option<EntityRef>,
    kind: &str, target: Option<[f64; 3]>, power: f32, inaccuracy: f32,
    damage: f64, kb: i32, pierce: i32, fire: i32,
) -> Option<u32> {
    let shooter_e = shooter.or(owner)?;
    let shooter_pos = shooter_e.position(host)?;
    let eye = shooter_e.eye_position(host).unwrap_or([shooter_pos[0], shooter_pos[1] + 1.5, shooter_pos[2]]);
    let owner_living = host.living(shooter_e).or_else(|| owner.and_then(|o| host.living(o)))?;
    let tp = target.unwrap_or([eye[0], eye[1], eye[2] + 1.0]);
    let dx = tp[0] - eye[0]; let dy = tp[1] - eye[1]; let dz = tp[2] - eye[2];
    let horiz = (dx * dx + dz * dz).sqrt();
    let yaw = (-dx).atan2(dz).to_degrees() as f32;
    let pitch = (-dy).atan2(horiz).to_degrees() as f32;
    let _ = shooter_e.set_rotation(host, yaw, pitch);
    let kind_id = if kind.contains(':') { kind.to_string() } else { format!("orespawn:{kind}") };
    let short = kind_id.rsplit(':').next().unwrap_or(&kind_id).to_string();
    let item = projectile_item(&short);
    let Some(ik) = Identifier::parse(item).ok().and_then(|i| host.item_key(&i)) else {
        let _ = target; return None;
    };
    let stack = ItemStack::of(ik);
    let Ok(pid) = Identifier::parse(&kind_id) else { return None; };
    let projectiles = host.spawn_projectile_from_rotation(owner_living, &pid, &stack, 0.0, power, inaccuracy);
    if let Some(p) = projectiles {
        let eid = p.entity().id();
        if fire > 0 { let _ = p.entity().set_remaining_fire_ticks(host, fire); }
        proj_meta().lock().unwrap().insert(eid, ProjMeta { damage, kb, pierce, fire, owner: owner.map(|o| o.id()).unwrap_or(0), kind: short });
        return Some(eid);
    }
    // fallback to vanilla arrow when custom thrown type is unavailable
    let Ok(arrow_id) = Identifier::parse("minecraft:arrow") else { return None; };
    let Some(ak) = host.item_key(&arrow_id) else { return None; };
    let astack = ItemStack::of(ak);
    if let Some(p) = host.spawn_projectile_from_rotation(owner_living, &arrow_id, &astack, 0.0, power, inaccuracy) {
        let eid = p.entity().id();
        let _ = p.set_base_damage(host, damage);
        if pierce > 0 { let _ = p.set_pierce_level(host, pierce.min(127) as i8); }
        if fire > 0 { let _ = p.entity().set_remaining_fire_ticks(host, fire); }
        proj_meta().lock().unwrap().insert(eid, ProjMeta { damage, kb, pierce, fire, owner: owner.map(|o| o.id()).unwrap_or(0), kind: short });
        return Some(eid);
    }
    None
}

#[derive(Default, Clone)]
struct OrigState {
    init: bool,
    ia: i32,
    ticks: i64,
    main_cd: i32,
    cd1: i32, cd2: i32, cd3: i32, cd4: i32, cd5: i32,
    life: i32,
    max_life: i32,
    turn_off: bool,
    owner: u32,
    face: u32,
    grabbed: u32,
    attack_phase: i32,
    dir: i32,
    speed: i32,
    loops: f64,
    remaining: i32,
    barrage_ticks: i32,
    laser_len: i32,
    ranged: i32,
    x: f64, y: f64, z: f64,
    started: bool,
}
impl OrigState { fn dir1(&mut self) -> i32 { if self.dir == 0 { self.dir = 1; } self.dir } fn speed1(&mut self) -> i32 { if self.speed == 0 { self.speed = 1; } self.speed } }
static STATE: OnceLock<Mutex<HashMap<u32, OrigState>>> = OnceLock::new();
fn states() -> &'static Mutex<HashMap<u32, OrigState>> { STATE.get_or_init(|| Mutex::new(HashMap::new())) }

#[derive(Clone)]
enum Act {
    Explode { dim: String, pos: [f64; 3], source: Option<u32>, radius: f32, break_blocks: bool },
    ClearSphere { dim: String, pos: [f64; 3], radius: i32 },
    SpawnMob { dim: String, kind: String, pos: [f64; 3], zero_motion: bool },
    SpawnEarthquake { dim: String, pos: [f64; 3], owner: u32, yaw_offset: f32 },
    SpawnLaser { dim: String, owner: u32, pos: [f64; 3], yaw: f32, pitch: f32, max_life: i32 },
    AoE { dim: String, pos: [f64; 3], radius: f64, exclude: Vec<String>, damage: f32, damage_type: String, source: u32, effect: Option<(String, i32, i32)>, kb: f64, airborne: bool },
    Shoot { dim: String, shooter: u32, owner: u32, kind: String, target: [f64; 3], power: f32, inaccuracy: f32, damage: f64, kb: i32, pierce: i32, fire: i32, sound: String },
    MobzillaDrop { dim: String, pos: [f64; 3], table: u8 },
    ClearBlocks { dim: String, center: [i32; 3], radius: i32, block: String, chance: f64, y_off: i32 },
    Lightning { dim: String, pos: [f64; 3] },
    RandomLightning { dim: String, center: [f64; 3], radius: f64, count: i32 },
    MobVelocity { dim: String, eid: u32, set: bool, vel: [f64; 3] },
    Heal { dim: String, eid: u32, effect: String, dur: i32, amp: i32 },
    RoboSlash { dim: String, eid: u32, kind: u8 },
    JeffBarrage { dim: String, eid: u32, tick: i32, phase: u8 },
    SetGrabbed { dim: String, eid: u32, target: u32, damage: f32 },
    SelfDamageArea { dim: String, eid: u32, radius: f64, damage: f32, exclude_self: bool, effect: Option<(String, i32, i32)>, airborne: bool },
    JeffSlash { dim: String, eid: u32 },
}
static QUEUE: OnceLock<Mutex<Vec<(i64, Act)>>> = OnceLock::new();
fn queue() -> &'static Mutex<Vec<(i64, Act)>> { QUEUE.get_or_init(|| Mutex::new(Vec::new())) }
fn schedule(delay: i64, act: Act) {
    let due = ORIG_TICK.load(Ordering::Relaxed) + delay.max(0);
    queue().lock().unwrap().push((due, act));
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let now = ORIG_TICK.fetch_add(1, Ordering::Relaxed) + 1;
    let mut due = Vec::new();
    {
        let mut q = queue().lock().unwrap();
        let mut rest = Vec::with_capacity(q.len());
        for (t, a) in q.drain(..) {
            if t <= now { due.push(a); } else { rest.push((t, a)); }
        }
        *q = rest;
    }
    for a in due { run_action(host, a); }
    if now % 20 == 0 {
        states().lock().unwrap().retain(|id, _| host.entity(*id).is_some());
        proj_meta().lock().unwrap().retain(|id, _| host.entity(*id).is_some());
    }
}

fn dim_level(host: &mut dyn ServerHost, dim: &str) -> Option<LevelRef> { host.level(dim) }
fn ent_of(host: &mut dyn ServerHost, id: u32) -> Option<EntityRef> { host.entity(id) }

fn run_action(host: &mut dyn ServerHost, act: Act) {
    match act {
        Act::Explode { dim, pos, source, radius, break_blocks } => {
            if let Some(level) = dim_level(host, &dim) {
                let src = source.and_then(|id| ent_of(host, id));
                explode(host, level, pos, src, radius, break_blocks, true);
            }
        }
        Act::ClearSphere { dim, pos, radius } => {
            if let Some(level) = dim_level(host, &dim) {
                let (cx, cy, cz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
                let r = radius;
                for x in -r..=r { for y in -r..=r { for z in -r..=r {
                    if x * x + y * y + z * z <= r * r {
                        if block_at(host, level, [cx + x, cy + y, cz + z]) != "minecraft:air" {
                            place(host, level, [cx + x, cy + y, cz + z], "minecraft:air");
                        }
                    }
                }}}
            }
        }
        Act::SpawnMob { dim, kind, pos, zero_motion } => {
            if let Some(level) = dim_level(host, &dim) {
                if let Some(e) = level.spawn_mob(host, &kind, pos, SpawnReason::MobSummoned) {
                    if zero_motion { let _ = e.set_velocity(host, [0.0, 0.0, 0.0]); }
                }
            }
        }
        Act::SpawnEarthquake { dim, pos, owner, yaw_offset } => {
            if let Some(level) = dim_level(host, &dim) {
                if let Some(e) = level.spawn_mob(host, "orespawn:earthquake", pos, SpawnReason::MobSummoned) {
                    if let Some(oe) = host.entity(owner) {
                        let rot = oe.rotation(host).unwrap_or([0.0, 0.0]);
                        let _ = e.set_rotation(host, rot[0] + yaw_offset, 0.0);
                        let yaw = f64::from(rot[0] + yaw_offset).to_radians();
                        let v = [-yaw.sin() * 1.0, 0.0, yaw.cos() * 1.0];
                        let _ = e.set_velocity(host, v);
                    }
                    let mut st = states().lock().unwrap();
                    let s = st.entry(e.id()).or_default();
                    s.owner = owner; s.init = true;
                }
            }
        }
        Act::SpawnLaser { dim, owner, pos, yaw, pitch, max_life } => {
            if let Some(level) = dim_level(host, &dim) {
                if let Some(e) = level.spawn_mob(host, "orespawn:laser", pos, SpawnReason::MobSummoned) {
                    let _ = e.set_rotation(host, yaw, pitch);
                    let _ = e.set_no_gravity(host, true);
                    let mut st = states().lock().unwrap();
                    let s = st.entry(e.id()).or_default();
                    s.owner = owner; s.max_life = max_life; s.life = 0; s.init = true;
                }
            }
        }
        Act::AoE { dim, pos, radius, exclude, damage, damage_type, source, effect, kb, airborne } => {
            if let Some(level) = dim_level(host, &dim) {
                let src = ent_of(host, source);
                let min = [pos[0] - radius, pos[1] - radius, pos[2] - radius];
                let max = [pos[0] + radius, pos[1] + radius, pos[2] + radius];
                if let Some(list) = level.entities_in(host, min, max) {
                    for e in list {
                        if Some(e.id()) == Some(source) && exclude.iter().any(|x| x == "self") { continue; }
                        let kind = e.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
                        let excluded = exclude.iter().any(|x| {
                            if x.contains(':') { x.as_str() == kind } else { kind.strip_prefix("orespawn:") == Some(x.as_str()) }
                        });
                        if excluded { continue; }
                        if host.living(e).is_none() { continue; }
                        let ep = e.position(host).unwrap_or(pos);
                        let dx = ep[0] - pos[0]; let dy = ep[1] - pos[1]; let dz = ep[2] - pos[2];
                        if dx * dx + dy * dy + dz * dz > radius * radius { continue; }
                        if damage > 0.0 { let _ = e.hurt(host, &damage_type, damage, src, src); }
                        if let Some((eff, dur, amp)) = &effect {
                            if let Some(l) = host.living(e) { add_effect(host, l, eff, *dur, *amp, false, false); }
                        }
                        if kb != 0.0 {
                            let v = if airborne { [0.0, 2.0, 0.0] } else { [ep[0].signum() * 0.0, kb, 0.0] };
                            if let Some(v0) = e.velocity(host) {
                                if airborne { let _ = e.set_velocity(host, [v0[0], kb, v0[2]]); }
                                else { let _ = e.set_velocity(host, [v0[0], kb, v0[2]]); }
                            } else { let _ = e.set_velocity(host, v); }
                        }
                    }
                }
            }
        }
        Act::Shoot { dim, shooter, owner, kind, target, power, inaccuracy, damage, kb, pierce, fire, sound } => {
            let se = ent_of(host, shooter).or_else(|| ent_of(host, owner));
            let oe = if owner != 0 { ent_of(host, owner) } else { None };
            if !sound.is_empty() {
                if let Some(level) = dim_level(host, &dim) {
                    if let Some(p) = se.and_then(|e| e.position(host)) {
                        let _ = level.play_sound(host, &sound, p, SoundSource::Hostile, 1.0, 1.0);
                    }
                }
            }
            let _ = spawn_shot(host, &dim, se, oe, &kind, Some(target), power, inaccuracy, damage, kb, pierce, fire);
        }
        Act::MobzillaDrop { dim, pos, table } => {
            if let Some(level) = dim_level(host, &dim) {
                match table {
                    0 => { for _ in 0..24 { drop_item(host, level, pos, "orespawn:mobzilla_scale", 1, 10); } }
                    1 => {
                        for _ in 0..5 { drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10); }
                        for _ in 0..7 { drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10); }
                        for _ in 0..3 { drop_item(host, level, pos, "orespawn:miners_dream", 1, 10); }
                        for _ in 0..3 { drop_item(host, level, pos, "orespawn:ruby_block", 1, 10); }
                        for _ in 0..4 { drop_item(host, level, pos, "orespawn:amethyst_block", 1, 10); }
                        drop_item(host, level, pos, "orespawn:thunder_staff", 1, 10);
                    }
                    3 => {
                        drop_item(host, level, pos, "minecraft:redstone_lamp", 1, 10);
                        for _ in 0..11 { drop_item(host, level, pos, "minecraft:redstone", 1, 10); }
                        for _ in 0..3 { drop_item(host, level, pos, "minecraft:repeater", 1, 10); }
                        for _ in 0..2 { drop_item(host, level, pos, "minecraft:dispenser", 1, 10); }
                        drop_item(host, level, pos, "minecraft:dropper", 1, 10);
                        for _ in 0..4 { drop_item(host, level, pos, "minecraft:redstone_torch", 1, 10); }
                        for _ in 0..27 { drop_item(host, level, pos, "orespawn:laser_charge", 1, 10); }
                        drop_item(host, level, pos, "orespawn:raygun", 1, 10);
                        if rand_f64() < 0.25 { drop_item(host, level, pos, "orespawn:impact", 1, 10); }
                    }
                    _ => {
                        for _ in 0..7 { drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10); }
                        for _ in 0..3 { drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10); }
                        drop_item(host, level, pos, "orespawn:uranium_block", 1, 10);
                        for _ in 0..4 { drop_item(host, level, pos, "orespawn:ruby_block", 1, 10); }
                        for _ in 0..5 { drop_item(host, level, pos, "orespawn:amethyst_block", 1, 10); }
                        drop_item(host, level, pos, "orespawn:ultimate_battle_axe", 1, 10);
                        for _ in 0..2 { drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10); }
                    }
                }
            }
        }
        Act::ClearBlocks { dim, center, radius, block, chance, y_off } => {
            if let Some(level) = dim_level(host, &dim) {
                for x in -radius..=radius { for y in -radius..=radius { for z in -radius..=radius {
                    let r = radius.max(1);
                    let dist = (x * x + y * y + z * z) as f64 / (r * r) as f64;
                    if dist > 1.0 { continue; }
                    if chance > 0.0 && rand_f64() > chance { continue; }
                    let p = [center[0] + x, center[1] + y + y_off, center[2] + z];
                    place(host, level, p, &block);
                }}}
            }
        }
        Act::Lightning { dim, pos } => {
            if let Some(level) = dim_level(host, &dim) { let _ = level.strike_lightning(host, pos, false); }
        }
        Act::RandomLightning { dim, center, radius, count } => {
            if let Some(level) = dim_level(host, &dim) {
                for _ in 0..count {
                    let x = center[0] + rand_range_f64(-radius, radius);
                    let y = center[1] + rand_range_f64(-radius, radius);
                    let z = center[2] + rand_range_f64(-radius, radius);
                    let _ = level.strike_lightning(host, [x, y, z], false);
                }
            }
        }
        Act::MobVelocity { dim, eid, set, vel } => {
            if let Some(e) = ent_of(host, eid) {
                if set { let _ = e.set_velocity(host, vel); }
                else if let Some(v) = e.velocity(host) { let _ = e.set_velocity(host, [v[0] + vel[0], v[1] + vel[1], v[2] + vel[2]]); }
            }
        }
        Act::Heal { dim, eid, effect, dur, amp } => {
            if let Some(e) = ent_of(host, eid) {
                if let Some(l) = host.living(e) { add_effect(host, l, &effect, dur, amp, false, false); }
            }
        }
        Act::RoboSlash { dim, eid, kind } => {
            if let (Some(level), Some(e)) = (dim_level(host, &dim), ent_of(host, eid)) {
                match kind {
                    0 => {
                        // Prepulsed Uppercut hit: front 6.5 box, 70 damage and launch
                        let ep = e.position(host).unwrap_or([0.0; 3]);
                        let Some((_, dir)) = crate::look(host, e) else { return; };
                        let center = [ep[0] + dir[0] * 2.5, ep[1] + 1.0, ep[2] + dir[2] * 2.5];
                        if let Some(list) = level.entities_in(host, [center[0] - 4.0, center[1] - 3.0, center[2] - 4.0], [center[0] + 4.0, center[1] + 4.0, center[2] + 4.0]) {
                            for t in list {
                                if t.id() == eid { continue; }
                                let k = t.kind(host).map(|x| x.id(host).to_owned()).unwrap_or_default();
                                if k.starts_with("orespawn:robo_") { continue; }
                                if host.living(t).is_some() {
                                    let _ = t.set_velocity(host, [dir[0] * 0.3, 2.6, dir[2] * 0.3]);
                                    let _ = t.hurt(host, "minecraft:mob_attack", 70.0, Some(e), Some(e));
                                }
                            }
                        }
                        let _ = e.set_velocity(host, [dir[0] * 1.0, 1.8, dir[2] * 1.0]);
                    }
                    _ => {}
                }
            }
        }
        Act::JeffBarrage { dim, eid, tick, phase } => {
            let Some(level) = dim_level(host, &dim) else { return; };
            let Some(e) = ent_of(host, eid) else { return; };
            if !e.is_alive(host).unwrap_or(false) { return; }
            let ep = e.position(host).unwrap_or([0.0; 3]);
            let Some((_, dir)) = crate::look(host, e) else { return; };
            if phase == 0 {
                // pull entities in 6.5 blocks to 7 blocks in front
                if let Some(list) = level.entities_in(host, [ep[0] - 6.5, ep[1] - 4.0, ep[2] - 6.5], [ep[0] + 6.5, ep[1] + 4.0, ep[2] + 6.5]) {
                    for t in list {
                        if t.id() == eid { continue; }
                        let k = t.kind(host).map(|x| x.id(host).to_owned()).unwrap_or_default();
                        if k == "orespawn:robo_sniper" || k == "orespawn:robo_pounder" || k == "orespawn:robo_gunner" { continue; }
                        if host.living(t).is_some() {
                            let _ = t.teleport_to(host, [ep[0] + dir[0] * 7.0, ep[1], ep[2] + dir[2] * 7.0], None);
                        }
                    }
                }
                // 30-tick loop: 6 damage per tick within 6.5
                for _ in 0..30 {
                    if let Some(list) = level.entities_in(host, [ep[0] - 6.5, ep[1] - 4.0, ep[2] - 6.5], [ep[0] + 6.5, ep[1] + 4.0, ep[2] + 6.5]) {
                        for t in list {
                            if t.id() == eid { continue; }
                            let k = t.kind(host).map(|x| x.id(host).to_owned()).unwrap_or_default();
                            if k == "orespawn:robo_sniper" || k == "orespawn:robo_pounder" || k == "orespawn:robo_gunner" { continue; }
                            if host.living(t).is_some() {
                                let _ = t.hurt(host, "minecraft:mob_attack", 6.0, Some(e), Some(e));
                            }
                        }
                    }
                }
                // final 20 damage and knockback
                if let Some(list) = level.entities_in(host, [ep[0] - 6.5, ep[1] - 4.0, ep[2] - 6.5], [ep[0] + 6.5, ep[1] + 4.0, ep[2] + 6.5]) {
                    for t in list {
                        if t.id() == eid { continue; }
                        let k = t.kind(host).map(|x| x.id(host).to_owned()).unwrap_or_default();
                        if k == "orespawn:robo_sniper" || k == "orespawn:robo_pounder" || k == "orespawn:robo_gunner" { continue; }
                        if host.living(t).is_some() {
                            let _ = t.hurt(host, "minecraft:mob_attack", 20.0, Some(e), Some(e));
                            let _ = t.set_velocity(host, [dir[0] * 5.0, 0.0, dir[2] * 5.0]);
                        }
                    }
                }
            }
        }
        Act::JeffSlash { dim, eid } => {
            if let (Some(level), Some(e)) = (dim_level(host, &dim), ent_of(host, eid)) {
                let ep = e.position(host).unwrap_or([0.0; 3]);
                let Some((_, dir)) = crate::look(host, e) else { return; };
                if let Some(list) = level.entities_in(host, [ep[0] - 6.5, ep[1] - 4.0, ep[2] - 6.5], [ep[0] + 6.5, ep[1] + 4.0, ep[2] + 6.5]) {
                    for t in list {
                        if t.id() == eid { continue; }
                        let k = t.kind(host).map(|x| x.id(host).to_owned()).unwrap_or_default();
                        if k == "orespawn:robo_sniper" || k == "orespawn:robo_pounder" || k == "orespawn:robo_gunner" { continue; }
                        let tp = t.position(host).unwrap_or(ep);
                        let dx = tp[0] - ep[0]; let dy = tp[1] - ep[1]; let dz = tp[2] - ep[2];
                        if dx * dx + dy * dy + dz * dz > 6.5 * 6.5 { continue; }
                        let _ = t.hurt(host, "minecraft:mob_attack", 70.0, Some(e), Some(e));
                        let _ = t.set_velocity(host, [dir[0] * 0.3, 2.6, dir[2] * 0.3]);
                    }
                }
                let _ = e.set_velocity(host, [dir[0], 1.8, dir[2]]);
            }
        }
        Act::SetGrabbed { dim, eid, target, damage } => {
            if let Some(e) = ent_of(host, eid) {
                if let Some(t) = ent_of(host, target) {
                    if t.is_alive(host).unwrap_or(false) {
                        if damage > 0.0 { let _ = t.hurt(host, "minecraft:mob_attack", damage, Some(e), Some(e)); }
                        let ep = e.position(host).unwrap_or([0.0; 3]);
                        let _ = t.teleport_to(host, [ep[0], ep[1] + 1.5, ep[2]], None);
                        states().lock().unwrap().entry(eid).or_default().grabbed = target;
                    }
                }
            }
        }
        Act::SelfDamageArea { dim, eid, radius, damage, exclude_self, effect, airborne } => {
            if let (Some(level), Some(e)) = (dim_level(host, &dim), ent_of(host, eid)) {
                let ep = e.position(host).unwrap_or([0.0; 3]);
                if let Some(list) = level.entities_in(host, [ep[0] - radius, ep[1] - 2.0, ep[2] - radius], [ep[0] + radius, ep[1] + 3.0, ep[2] + radius]) {
                    for t in list {
                        if exclude_self && t.id() == eid { continue; }
                        if host.living(t).is_none() { continue; }
                        let tp = t.position(host).unwrap_or(ep);
                        let dx = tp[0] - ep[0]; let dy = tp[1] - ep[1]; let dz = tp[2] - ep[2];
                        if dx * dx + dy * dy + dz * dz > radius * radius { continue; }
                        if damage > 0.0 { let _ = t.hurt(host, "minecraft:mob_attack", damage, Some(e), Some(e)); }
                        if let Some((ef, d, a)) = &effect { if let Some(l) = host.living(t) { add_effect(host, l, ef, *d, *a, false, false); } }
                        if airborne { let _ = t.set_velocity(host, [0.0, 2.0, 0.0]); }
                    }
                }
                if airborne { let _ = e.set_velocity(host, [0.0, 1.0, 0.0]); }
            }
        }
    }
}

// ---------------- Spawn placement checks (original SpawnPlacements.register) ----------------
fn is_animals_spawnable(id: &str) -> bool {
    matches!(id,
        "minecraft:grass_block" | "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:podzol" |
        "minecraft:rooted_dirt" | "minecraft:mycelium" | "minecraft:moss_block" | "minecraft:mud" |
        "minecraft:sand" | "minecraft:red_sand")
}

pub fn mob_spawn_placement_check(host: &dyn Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
    if !event.kind.starts_with("orespawn:") { return; }
    let name = event.kind.rsplit(':').next().unwrap_or(event.kind);
    // Original SpawnPlacements only run for natural/chunk generation placement checks.
    match event.reason {
        SpawnReason::Natural | SpawnReason::ChunkGeneration | SpawnReason::Spawner | SpawnReason::SpawnItemUse | SpawnReason::Command | SpawnReason::MobSummoned => {}
        _ => {}
    }
    let x = event.pos.x; let y = event.pos.y; let z = event.pos.z;
    let below = block_at(host, event.level, [x, y - 1, z]);
    let at = block_at(host, event.level, [x, y, z]);
    let bright = {
        let b = event.level.brightness(host, LightLayer::Block, [x, y, z]).unwrap_or(0);
        let s = event.level.brightness(host, LightLayer::Sky, [x, y, z]).unwrap_or(0);
        b.max(s)
    };
    let grass_ok = is_animals_spawnable(&below) && bright > 8;
    let water_ok = at == "minecraft:water" && below == "minecraft:water";
    let result = match name {
        "alien" => at == "orespawn:corrupted_grass" || at == "orespawn:compressed_grass",
        "apple_cow" | "baryonyx" | "bird" | "black_and_white_butterfly" | "blue_bird" | "brown_ant" |
        "brown_bird" | "butterfly" | "camarasaurus" | "craziness_awakened_coin" | "crystal_apple_cow" |
        "dimetrodon" | "easter_bunny" | "enchanted_golden_apple_cow" | "ent_minion" | "flame_moth" |
        "golden_apple_cow" | "gray_bird" | "green_bird" | "moth" | "mothra" | "peacock" | "pink_bird" |
        "platypus" | "rainbow_ant" | "red_ant" | "stink_bug" | "termite" | "terrible_terror" | "trex" |
        "unstable_ant" => grass_ok,
        "attack_squid" | "duck" | "irukanji" | "luckyduck" | "sea_monster" | "sea_viper" | "water_dragon" | "whale" => water_ok,
        "rainbow_crab" => (below == "minecraft:sand" || below == "minecraft:water") && rand_f64() < 0.4,
        "emperor_scorpion" => below == "minecraft:sand" && rand_f64() < 0.4,
        "rhyno_beetle" => below == "orespawn:compressed_grass",
        "dungeon_beast" | "rat" => below != "orespawn:crystal_grass",
        "hercules_beetle" | "large_worm" | "mantis" | "triffid" | "wasp" => below != "orespawn:compressed_stone",
        "molenoid" => {
            let day = event.level.day_time(host).map(|t| t.rem_euclid(24000) < 12000).unwrap_or(false);
            let biome = event.level.biome_at(host, [x, y, z]).unwrap_or_default();
            day && biome == "minecraft:plains"
        }
        // DOROCKSSPAWN default false
        "rock" | "wither_rock" | "exploding_rock" => false,
        _ => { return; }
    };
    *event.result = if result { SpawnCheck::Succeed } else { SpawnCheck::Fail };
}

// ---------------- Damage immunity (original m_6469_ overrides) ----------------
fn dt_suffix(dt: &str) -> &str { dt.rsplit(':').next().unwrap_or(dt) }
pub fn living_incoming_damage_cancel(kind: &str, damage_type: &str) -> bool {
    let Some(name) = kind.strip_prefix("orespawn:") else { return false; };
    let dt = dt_suffix(damage_type);
    let drown = dt == "drown";
    let fall = dt == "fall";
    let fire = dt == "in_fire" || dt == "on_fire" || dt == "lava";
    let cactus = dt == "cactus";
    let lightning = dt == "lightning_bolt";
    let explosion = dt == "explosion" || dt == "player_explosion";
    let arrow = dt == "arrow" || dt == "mob_projectile" || dt == "thrown";
    let potion = dt == "indirect_magic" || dt == "magic" || dt == "thorns" || dt == "sonic_boom";
    if name == "bomb" { return fire || arrow || potion || fall || cactus || drown || lightning || explosion; }
    if matches!(name, "attack_squid" | "dimetrodon" | "duck" | "luckyduck" | "mad_duck" | "irukanji" |
        "passivesquid" | "platypus" | "rainbow_crab" | "sea_monster" | "sea_viper" | "water_dragon" | "triffid" | "whale") && drown { return true; }
    if matches!(name, "brown_ant" | "emperor_scorpion" | "hercules_beetle" | "jumpy_bug" | "mobzilla" |
        "rainbow_ant" | "red_ant" | "rhyno_beetle" | "robo_jeffery" | "termite" | "the_king" | "unstable_ant") && fall { return true; }
    if matches!(name, "the_king" | "mobzilla" | "emperor_scorpion" | "rhyno_beetle" | "robo_sniper") && fire { return true; }
    if matches!(name, "the_king" | "mobzilla" | "robo_sniper" | "emperor_scorpion" | "the_kraken" | "bomb") && lightning { return true; }
    if matches!(name, "the_king" | "mobzilla" | "mothra" | "rhyno_beetle" | "bomb") && explosion { return true; }
    if matches!(name, "the_king" | "bomb" | "triffid") && cactus { return true; }
    if matches!(name, "the_king" | "bomb" | "triffid") && arrow { return true; }
    if matches!(name, "the_king" | "bomb" | "basilisc" | "scorpion" | "spit_bug" | "jumpy_bug" | "robo_jeffery" | "stink_bug") && potion { return true; }
    false
}

// ---------------- Death hooks ----------------
pub fn pending_delayed_drops(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], delay: i64, table: u8) {
    let dim = host.dimension().to_owned();
    let _ = level;
    schedule(delay, Act::MobzillaDrop { dim, pos, table });
}

pub fn on_mob_died(host: &mut dyn ServerHost, event: &mut MobDiedEvent<'_>) {
    if !event.kind.starts_with("orespawn:") { return; }
    let name = event.kind.rsplit(':').next().unwrap_or(event.kind).to_string();
    let dim = host.dimension().to_owned();
    let e = host.entity(event.entity);
    let pos = e.and_then(|x| x.position(host)).unwrap_or([0.0; 3]);
    states().lock().unwrap().remove(&event.entity);
    let Some(level) = host.level(&dim) else { return; };
    if death_drops::dispatch(host, level, &name, pos) { return; }
    match name.as_str() {
        "basilisc" => {
            drop_item(host, level, pos, "orespawn:basilisc_scale", 1, 10);
            for _ in 0..rand_range_i32(1, 3) {
                for _ in 0..rand_range_i32(0, 1) { drop_item(host, level, pos, "orespawn:emeralds_armor_helmet", 1, 10); }
                for _ in 0..rand_range_i32(4, 9) { drop_item(host, level, pos, "minecraft:emerald", 1, 10); }
                for _ in 0..rand_range_i32(1, 2) { drop_item(host, level, pos, "minecraft:emerald_block", 1, 10); }
                for _ in 0..rand_range_i32(3, 5) { drop_item(host, level, pos, "minecraft:emerald_ore", 1, 10); }
            }
        }
        "robo_jeffery" => {
            schedule(35, Act::Explode { dim: dim.clone(), pos, source: None, radius: 5.0, break_blocks: true });
            schedule(40, Act::MobzillaDrop { dim, pos, table: 3 });
        }
        _ => {}
    }
}

// ---------------- Projectile impact hooks ----------------
pub fn on_projectile_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    if !event.kind.starts_with("orespawn:") { return; }
    let short = event.kind.rsplit(':').next().unwrap_or(event.kind).to_string();
    let meta = proj_meta().lock().unwrap().remove(&event.projectile);
    let dim = event.dimension.to_owned();
    let Some(level) = host.level(&dim) else { return; };
    let at = event.at;
    let proj = host.entity(event.projectile);
    if let Some(target_id) = event.entity {
        if let Some(target) = host.entity(target_id) {
            let tk = target.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
            let src_owner = meta.as_ref().and_then(|m| if m.owner != 0 { host.entity(m.owner) } else { None });
            if let Some(m) = &meta {
                if m.damage > 0.0 {
                    let _ = target.hurt(host, "minecraft:mob_projectile", m.damage as f32, proj, src_owner.or(proj));
                }
                if m.kb > 0 {
                    if let Some(v) = target.velocity(host) {
                        let _ = target.set_velocity(host, [v[0], v[1], v[2]]);
                    }
                }
            } else if let Some(p) = proj {
                // default arrow-like damage when spawned without metadata
                let _ = target.hurt(host, "minecraft:mob_projectile", 2.0, Some(p), src_owner);
            }
            match short.as_str() {
                "kraklightning" => {
                    if tk != "orespawn:the_king" {
                        let _ = level.strike_lightning(host, at, false);
                        explode(host, level, at, proj, 2.0, true, true);
                    }
                }
                "cicle" => { if let Some(l) = host.living(target) { add_effect(host, l, "minecraft:slowness", 85, 2, false, false); } }
                "witherrockkk" => { if let Some(l) = host.living(target) { add_effect(host, l, "minecraft:wither", 200, 1, false, false); } }
                "explode_rock" => { explode(host, level, at, proj, 3.0, false, true); }
                "spit" => { if let Some(l) = host.living(target) { add_effect(host, l, "minecraft:poison", 90, 2, false, false); } }
                "stinger" => { if let Some(l) = host.living(target) { add_effect(host, l, "minecraft:poison", 120, 10, false, false); } }
                "squidcghar" => {
                    let _ = level.spawn_mob(host, "orespawn:passivesquid", [at[0], at[1] + 1.0, at[2]], SpawnReason::MobSummoned);
                }
                "king_proj" => {
                    // original branch chain; first roll 1 -> 3 bolts, 2 -> explosion, else another roll
                    let r = rand_range_i32(1, 3);
                    if r == 1 { for _ in 0..3 { let _ = level.strike_lightning(host, at, false); } }
                    else if r == 2 { explode(host, level, at, proj, 5.0, true, true); }
                    else if rand_range_i32(1, 3) == 1 {
                        for _ in 0..3 { let _ = level.strike_lightning(host, at, false); }
                        explode(host, level, at, proj, 5.0, true, true);
                    }
                }
                "cobweb_bullet" => {
                    // original checks block hits; also apply on entity impact if block path
                    place_sphere(host, level, at, "minecraft:cobweb", true);
                }
                "molenoid_bullet" => {
                    place_sphere(host, level, at, "orespawn:molenoid_soil", false);
                }
                _ => {}
            }
        }
    } else {
        // block impact
        match short.as_str() {
            "dynamites" => { explode(host, level, at, proj, 5.0, true, true); }
            "mothraf_ireabl" => { explode(host, level, at, proj, 5.0, false, true); }
            "mobzillaball" => { explode(host, level, at, proj, 10.0, true, true); }
            "robogunnercharge" => { explode(host, level, at, proj, 1.0, true, true); }
            "rayray" => { explode(host, level, at, proj, 8.0, true, true); }
            "nnh" => { place_ice_nnh(host, level, at); }
            "king_proj" => {
                let r = rand_range_i32(1, 3);
                if r == 1 { for _ in 0..3 { let _ = level.strike_lightning(host, at, false); } }
                else if r == 2 { explode(host, level, at, proj, 5.0, true, true); }
                else if rand_range_i32(1, 3) == 1 {
                    for _ in 0..3 { let _ = level.strike_lightning(host, at, false); }
                    explode(host, level, at, proj, 5.0, true, true);
                }
            }
            "thunder" | "ult_trident" => { let _ = level.strike_lightning(host, at, false); }
            "explode" => { explode(host, level, at, proj, 8.0, true, true); }
            "cobweb_bullet" => { place_sphere(host, level, at, "minecraft:cobweb", true); }
            "molenoid_bullet" => { place_sphere(host, level, at, "orespawn:molenoid_soil", false); }
            "ultimate_ray" => { explode(host, level, at, proj, 12.0, true, true); }
            "krakens_thunder" => {
                explode(host, level, at, proj, 5.0, true, true);
                for _ in 0..10 {
                    let p = [at[0] + rand_range_i32(1, 5) as f64, at[1] + rand_range_i32(1, 5) as f64, at[2] + rand_range_i32(1, 5) as f64];
                    let _ = level.strike_lightning(host, p, false);
                }
            }
            "kraklightning" => { let _ = level.strike_lightning(host, at, false); }
            "squidcghar" => {
                let _ = level.spawn_mob(host, "orespawn:passivesquid", [at[0], at[1] + 1.0, at[2]], SpawnReason::MobSummoned);
            }
            _ => {}
        }
    }
    // cap projectile life for our custom arrow-like projectiles? original AI discards in air after inGround for 1 tick:
    if let (Some(p), Some(m)) = (proj, &meta) {
        let _ = p;
    }
}

fn place_sphere(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], id: &str, random_radius: bool) {
    let (rx, ry, rz) = if random_radius {
        let r = rand_range_i32(1, 3) - 1;
        (r, r, r)
    } else { (1, 1, 1) };
    let (cx, cy, cz) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    for i in -ry..=ry { for x in -rx..=rx { for z in -rz..=rz {
        if rx == 0 && ry == 0 && rz == 0 {
            // Java double NaN comparison makes radius 0 place nothing
        } else {
            let d = (x * x) as f64 / (rx.max(1) * rx.max(1)) as f64
                + (i * i) as f64 / (ry.max(1) * ry.max(1)) as f64
                + (z * z) as f64 / (rz.max(1) * rz.max(1)) as f64;
            if d <= 1.0 { place(host, level, [cx + x, cy + i, cz + z], id); }
        }
    }}}
}

fn place_ice_nnh(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) {
    let r = rand_range_i32(1, 3) - 1;
    let (cx, cy, cz) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    for i in -r..=r { for x in -r..=r { for z in -r..=r {
        let p = [cx + x, cy + i, cz + z];
        place(host, level, p, "minecraft:ice");
        let _ = level.strike_lightning(host, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5], false);
    }}}
}

// ---------------- Runtime state helpers ----------------
pub fn should_skip_ai_movement(_host: &dyn Host, id: u32, name: &str) -> bool {
    if matches!(name, "earthquake" | "laser" | "emperorscorpionface") { return true; }
    let st = states().lock().unwrap();
    if let Some(s) = st.get(&id) {
        if name == "bomb_bot" && (s.started || s.remaining > 0) { return true; }
        if name == "robo_jeffery" && (s.remaining > 0 || s.attack_phase == 2) { return true; }
        if name == "rhyno_beetle" && s.remaining > 0 { return true; }
        if name == "emperor_scorpion" && s.attack_phase == 1 { return true; }
    }
    false
}

fn target_info(host: &dyn Host, e: EntityRef) -> Option<(LivingRef, EntityRef, [f64; 3], f64)> {
    let m = host.mob(e)?;
    let t = m.target(host)?;
    let te = t.entity();
    if !te.is_alive(host).unwrap_or(false) { return None; }
    let ep = e.position(host)?;
    let tp = te.position(host)?;
    let d = ((tp[0] - ep[0]).powi(2) + (tp[1] - ep[1]).powi(2) + (tp[2] - ep[2]).powi(2)).sqrt();
    Some((t, te, tp, d))
}

fn shield_living(host: &mut dyn ServerHost, e: EntityRef, eff: &str, dur: i32, amp: i32) {
    if let Some(l) = host.living(e) { add_effect(host, l, eff, dur, amp, false, false); }
}

fn has_eff(host: &dyn Host, l: LivingRef, id: &str) -> bool {
    let Some(k) = host.effect_key(id) else { return false; };
    l.effect(host, k).is_some()
}

fn remove_eff(host: &mut dyn ServerHost, l: LivingRef, id: &str) {
    if let Some(k) = host.effect_key(id) {
        let _ = l.remove_effect(host, k);
    }
}

fn shoot_at(host: &mut dyn ServerHost, dim: &str, e: EntityRef, kind: &str, target: [f64; 3],
            power: f32, inacc: f32, damage: f64, kb: i32, pierce: i32, fire: i32, sound: &str, delay: i64) {
    let eid = e.id();
    let act = Act::Shoot {
        dim: dim.to_string(), shooter: eid, owner: eid, kind: kind.to_string(), target,
        power, inaccuracy: inacc, damage, kb, pierce, fire, sound: sound.to_string(),
    };
    if delay <= 0 { run_action(host, act); } else { schedule(delay, act); }
}

fn init_state(host: &mut dyn ServerHost, dim: &str, e: EntityRef, name: &str, pos: [f64; 3], st: &mut OrigState) {
    st.init = true;
    let Some(level) = host.level(dim) else { return; };
    match name {
        "triffid" => {
            shield_living(host, e, "minecraft:slowness", -1, 100);
        }
        "laser" => {
            let _ = e.set_no_gravity(host, true);
            st.life = 0; st.max_life = 100;
        }
        "earthquake" => {
            let _ = e.set_no_gravity(host, true);
        }
        "bomb" => {
            // BombOnInitialEntitySpawn: facing zero, fuse 21 ticks -> clear ball r15, TNT explosion 12
            let _ = e.set_rotation(host, 0.0, 0.0);
            st.remaining = 21;
        }
        "robo_jeffery" => { st.main_cd = 150; }
        "mobzilla" => { if let Some(l) = host.living(e) { let _ = l.set_health(host, 4000.0); } }
        "the_king" => { if let Some(l) = host.living(e) { let _ = l.set_health(host, 7000.0); } }
        "bird" => {
            if rand_range_i32(1, 6) == 1 {
                let _ = e.discard(host);
                let _ = level.spawn_mob(host, "orespawn:blue_bird", pos, SpawnReason::MobSummoned);
            }
        }
        "butterfly" => {
            if rand_f64() < 0.4 {
                let _ = e.discard(host);
                let _ = level.spawn_mob(host, "orespawn:black_and_white_butterfly", pos, SpawnReason::MobSummoned);
            }
        }
        "moth" => {
            if rand_f64() < 0.4 {
                let _ = e.discard(host);
                let _ = level.spawn_mob(host, "orespawn:flame_moth", pos, SpawnReason::MobSummoned);
            }
        }
        _ => {}
    }
}

fn tick_emperor_face(host: &mut dyn ServerHost, e: EntityRef, st: &mut OrigState) {
    if !e.is_passenger(host).unwrap_or(false) {
        let _ = e.discard(host);
        return;
    }
    let Some(vehicle) = e.vehicle(host) else { return; };
    if host.mob(vehicle).and_then(|m| m.target(host)).is_none() { return; }
    if st.cd1 <= 0 {
        st.cd1 = 2;
        let ep = e.position(host).unwrap_or([0.0; 3]);
        let d = st.dir1();
        st.loops += d as f64;
        let tp = host.mob(vehicle).and_then(|m| m.target(host)).and_then(|t| t.entity().position(host)).unwrap_or(ep);
        let angle = std::f64::consts::PI * 2.0 / 40.0 * st.loops;
        let look = [
            tp[0] + 0.5 + angle.cos() * 15.0,
            tp[1] + 1.0,
            tp[2] + 0.5 + angle.sin() * 15.0,
        ];
        if let Some(fm) = host.mob(e) { let _ = fm.look_at(host, look); }
        let v = vehicle.velocity(host).unwrap_or([0.0, 0.0, 0.0]);
        let Some((_, dir)) = crate::look(host, e) else { return; };
        let sp = st.speed1() as f64;
        if v[0].abs() < 0.1 && v[2].abs() < 0.1 {
            let _ = vehicle.set_velocity(host, [dir[0] * d as f64, 0.235, dir[2] * sp]);
        } else {
            let _ = vehicle.set_velocity(host, [dir[0] * sp, v[1] - 0.025, dir[2] * sp]);
        }
        let erot = e.rotation(host).map(|r| r[0]).unwrap_or(0.0);
        let _ = vehicle.set_rotation(host, erot, 0.0);
        if rand_f64() < 0.0065 { st.dir = d * -1; }
        if rand_f64() < 0.0075 { st.dir = d * -1; }
        if rand_f64() < 0.006 { st.speed = 1; }
    }
}

fn tick_emperor(host: &mut dyn ServerHost, dim: &str, level: LevelRef, e: EntityRef, pos: [f64; 3], st: &mut OrigState) {
    let target = target_info(host, e);
    let tdata: Option<(u32, [f64; 3], f64)> = target.as_ref().map(|(_, te, tp, d)| (te.id(), *tp, *d));
    // face management (when not riding)
    if !e.is_passenger(host).unwrap_or(false) {
        if st.attack_phase == 1 {
            if let Some((_, _, dist)) = tdata {
                if dist < 15.0 && st.face == 0 {
                    if let Some(face) = level.spawn_mob(host, "orespawn:emperorscorpionface", pos, SpawnReason::MobSummoned) {
                        let _ = face.start_riding(host, e, true);
                        st.face = face.id();
                    }
                }
            }
        }
        if st.attack_phase == 0 {
            if st.face != 0 {
                if let Some(face) = host.entity(st.face) { let _ = face.discard(host); }
                st.face = 0;
            }
        } else if st.face == 0 {
            // look for a ridden face within 2.5 blocks
            if let Some(list) = level.entities_in(host, [pos[0] - 2.5, pos[1] - 2.5, pos[2] - 2.5], [pos[0] + 2.5, pos[1] + 2.5, pos[2] + 2.5]) {
                for en in list {
                    let k = en.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
                    if k == "orespawn:emperorscorpionface" && en.vehicle(host).map(|v| v.id() == e.id()).unwrap_or(false) {
                        st.face = en.id();
                    }
                }
            }
        }
        if st.cd1 <= 0 && rand_f64() < 0.05 {
            if st.attack_phase == 0 {
                st.main_cd = 40; st.cd1 = 125; st.attack_phase = 1;
            } else {
                st.main_cd = 40; st.cd1 = 350; st.attack_phase = 0;
            }
        }
    }
    let Some((tid, tp, dist)) = tdata else { return; };
    if st.attack_phase == 1 { return; } // face drives the charge
    if st.main_cd <= 0 {
        // Tail Poke
        if rand_f64() < 0.06 && st.cd3 <= 0 {
            st.main_cd = 40; st.cd3 = 150;
            let eid = e.id();
            let hp = if dist > 0.1 { [pos[0] + (tp[0] - pos[0]) / dist * 3.0, tp[1], pos[2] + (tp[2] - pos[2]) / dist * 3.0] } else { tp };
            schedule(18, Act::AoE {
                dim: dim.to_string(), pos: hp,
                radius: 5.0, exclude: vec!["orespawn:emperor_scorpion".into(), "orespawn:scorpion".into()], damage: 45.0,
                damage_type: "minecraft:mob_attack".into(), source: eid,
                effect: Some(("minecraft:poison".into(), 150, 8)), kb: 0.0, airborne: false,
            });
            let _ = level.play_sound(host, "minecraft:entity.spider.attack", pos, SoundSource::Hostile, 1.0, 1.0);
        }
        // summon scorpions
        if rand_f64() < 0.035 && st.cd4 <= 0 {
            st.cd4 = 150;
            for _ in 0..rand_range_i32(1, 4) {
                let p = [pos[0] + rand_range_f64(-3.0, 3.0), pos[1], pos[2] + rand_range_f64(-3.0, 3.0)];
                let _ = level.spawn_mob(host, "orespawn:scorpion", p, SpawnReason::MobSummoned);
            }
        }
        if dist < 5.0 && rand_f64() < 0.1 {
            st.main_cd = 17;
            let eid = e.id();
            schedule(9, Act::SelfDamageArea {
                dim: dim.to_string(), eid, radius: 6.0, damage: 35.0, exclude_self: true,
                effect: None, airborne: false,
            });
        }
    }
    if st.cd1 <= 0 && rand_f64() < 0.05 && dist < 8.0 {
        let eid = e.id();
        let (_, dir) = match crate::look(host, e) { Some(x) => x, None => return };
        if rand_f64() < 0.2 && st.cd2 <= 0 {
            st.cd2 = 150; st.main_cd = 101;
            schedule(10, Act::MobVelocity { dim: dim.to_string(), eid, set: true, vel: [dir[0] * 3.0, dir[1] + 0.25, dir[2] * 3.0] });
            schedule(16, Act::SetGrabbed { dim: dim.to_string(), eid, target: tid, damage: 25.0 });
        } else if rand_f64() < 0.5 {
            st.cd3 = 100;
            schedule(15, Act::MobVelocity { dim: dim.to_string(), eid, set: true, vel: [dir[0] * 3.0, dir[1] + 0.25, dir[2] * 3.0] });
            schedule(17, Act::SelfDamageArea {
                dim: dim.to_string(), eid, radius: 6.0, damage: 45.0, exclude_self: true,
                effect: Some(("minecraft:poison".into(), 150, 8)), airborne: false,
            });
        } else {
            st.main_cd = 101;
            schedule(10, Act::MobVelocity { dim: dim.to_string(), eid, set: true, vel: [dir[0] * 4.0, dir[1] + 0.25, dir[2] * 4.0] });
            for i in 0..10 {
                schedule(16 + i * 2, Act::SelfDamageArea {
                    dim: dim.to_string(), eid, radius: 5.0, damage: 25.0, exclude_self: true, effect: None, airborne: false,
                });
            }
        }
    }
    if st.cd2 <= 0 && dist < 8.0 && rand_f64() < 0.02 {
        st.cd2 = 400; st.main_cd = 101;
        let eid = e.id();
        schedule(16, Act::SetGrabbed { dim: dim.to_string(), eid, target: tid, damage: 15.0 });
    }
    // grabbed target maintenance (every 15 ticks)
    if st.cd5 <= 0 && st.grabbed != 0 {
        st.cd5 = 15;
        let eid = e.id();
        let gid = st.grabbed;
        if let Some(g) = host.entity(gid) {
            if g.is_alive(host).unwrap_or(false) {
                let gp = g.position(host).unwrap_or(pos);
                let d = ((gp[0] - pos[0]).powi(2) + (gp[1] - pos[1]).powi(2) + (gp[2] - pos[2]).powi(2)).sqrt();
                if d > 10.0 {
                    st.grabbed = 0;
                } else {
                    let _ = g.teleport_to(host, [pos[0], pos[1] + 1.5, pos[2]], None);
                    let _ = g.hurt(host, "minecraft:mob_attack", 5.0, Some(e), Some(e));
                    if let Some(l) = host.living(g) {
                        add_effect(host, l, "minecraft:wither", 30, 5, false, false);
                    }
                }
            } else { st.grabbed = 0; }
        } else { st.grabbed = 0; }
    }
}

// ---------------- Per-mob original tick dispatch ----------------
pub fn on_mob_tick(host: &mut dyn ServerHost, level: LevelRef, dim: &str, e: EntityRef, name: &str, pos: [f64; 3]) {
    let id = e.id();
    let mut st = {
        let mut g = states().lock().unwrap();
        let s = g.entry(id).or_default();
        if !s.init { init_state(host, dim, e, name, pos, s); }
        s.ticks += 1;
        if s.main_cd >= 1 { s.main_cd -= 1; }
        if s.cd1 >= 1 { s.cd1 -= 1; }
        if s.cd2 >= 1 { s.cd2 -= 1; }
        if s.cd3 >= 1 { s.cd3 -= 1; }
        if s.cd4 >= 1 { s.cd4 -= 1; }
        if s.cd5 >= 1 { s.cd5 -= 1; }
        s.clone()
    };
    let target = target_info(host, e);
    match name {
        "basilisc" => {
            if target.is_some() {
                st.ia += 1;
                if st.ia == 50 {
                    if let Some((_, _, tp, _)) = target {
                        let eid = e.id();
                        run_action(host, Act::AoE { dim: dim.into(), pos: tp, radius: 3.5,
                            exclude: vec!["orespawn:basilisc".into()], damage: 0.0, damage_type: "minecraft:mob_attack".into(),
                            source: eid, effect: Some(("minecraft:slowness".into(), 250, 4)), kb: 0.0, airborne: false });
                    }
                }
                if st.ia == 100 { st.ia = 0; }
            }
        }
        "bomb_bot" => {
            if !st.started {
                if let Some(list) = level.entities_in(host, [pos[0] - 1.5, pos[1] - 1.5, pos[2] - 1.5], [pos[0] + 1.5, pos[1] + 1.5, pos[2] + 1.5]) {
                    for en in list {
                        if en.kind(host).map(|k| { let k = k.id(host); k == "minecraft:player" || k == "minecraft:villager" }).unwrap_or(false) {
                            st.started = true; st.remaining = 35;
                            break;
                        }
                    }
                }
            } else {
                st.remaining -= 1;
                if st.remaining <= 0 {
                    let _ = e.discard(host);
                    run_action(host, Act::Explode { dim: dim.into(), pos, source: Some(id), radius: 2.0, break_blocks: true });
                }
            }
        }
        "jumpy_bug" => {
            if target.is_some() {
                st.ia += 1;
                if st.ia == 100 || st.ia == 200 || st.ia == 300 {
                    let _ = e.set_velocity(host, [0.0, 2.0, 0.0]);
                    if st.ia == 100 {
                        for _ in 0..rand_range_i32(3, 5) {
                            let p = [pos[0] + rand_range_f64(-2.0, 2.0), pos[1], pos[2] + rand_range_f64(-2.0, 2.0)];
                            let _ = level.spawn_mob(host, "orespawn:spit_bug", p, SpawnReason::MobSummoned);
                        }
                    }
                }
                if st.ia == 350 { st.ia = 0; }
            }
        }
        "scorpion" => {
            if let Some(l) = host.living(e) {
                if has_eff(host, l, "minecraft:poison") { remove_eff(host, l, "minecraft:poison"); }
            }
        }
        "ent" => {
            if target.is_some() {
                st.ia += 1;
                let eid = e.id();
                match st.ia {
                    125 => {
                        for _ in 0..rand_range_i32(3, 10) {
                            let p = [pos[0] + rand_range_f64(-3.0, 3.0), pos[1], pos[2] + rand_range_f64(-3.0, 3.0)];
                            let _ = level.spawn_mob(host, "orespawn:ent_minion", p, SpawnReason::MobSummoned);
                        }
                    }
                    250 => {
                        run_action(host, Act::AoE { dim: dim.into(), pos, radius: 3.5,
                            exclude: vec!["orespawn:ent".into(), "orespawn:ent_minion".into()], damage: 0.0, damage_type: "minecraft:mob_attack".into(),
                            source: eid, effect: Some(("minecraft:weakness".into(), 125, 2)), kb: 0.0, airborne: false });
                        shield_living(host, e, "minecraft:strength", 125, 5);
                    }
                    345 => {
                        run_action(host, Act::AoE { dim: dim.into(), pos, radius: 3.5,
                            exclude: vec!["orespawn:ent".into(), "orespawn:ent_minion".into()], damage: 8.0, damage_type: "minecraft:generic".into(),
                            source: eid, effect: None, kb: 0.0, airborne: false });
                    }
                    435 => {
                        run_action(host, Act::AoE { dim: dim.into(), pos, radius: 3.5,
                            exclude: vec!["orespawn:ent".into(), "orespawn:ent_minion".into()], damage: 0.0, damage_type: "minecraft:mob_attack".into(),
                            source: eid, effect: Some(("minecraft:slowness".into(), 125, 6)), kb: 0.0, airborne: false });
                    }
                    535 => { st.ia = 0; }
                    _ => {}
                }
            }
        }
        "molenoid" => {
            if target.is_some() {
                st.ia += 1;
                if st.ia >= 200 && st.ia < 250 && st.ia % 3 == 0 {
                    if let Some((_, _, tp, _)) = target {
                        for k in 0..5 {
                            shoot_at(host, dim, e, "orespawn:molenoid_bullet", tp, 3.0, 5.0, 5.0, 1, 0, 100, "minecraft:entity.arrow.shoot", (k * 3) as i64);
                        }
                    }
                }
                if st.ia == 250 { st.ia = 0; }
            }
        }
        "mothra" => {
            if let Some((_, _, tp, dist)) = target {
                st.ia += 1;
                if st.ia >= 35 && st.ia < 50 && st.ia % 3 == 0 {
                    for k in 0..5 {
                        shoot_at(host, dim, e, "orespawn:mothraf_ireabl", tp, 3.0, 10.0, 5.0, 1, 0, 100, "minecraft:entity.blaze.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 50 { st.ia = 0; }
                if st.ranged <= 0 && dist <= 50.0 {
                    st.ranged = 50;
                    shoot_at(host, dim, e, "orespawn:mothraf_ireabl", tp, 2.0, 12.0, 3.0, 1, 0, 0, "minecraft:entity.blaze.shoot", 0);
                }
            }
        }
        "triffid" => {
            if let Some((_, _, tp, _)) = target {
                st.ia += 1;
                if st.ia >= 50 && st.ia < 100 && st.ia % 3 == 0 {
                    let eid = e.id();
                    run_action(host, Act::AoE { dim: dim.into(), pos: tp, radius: 2.5,
                        exclude: vec!["orespawn:triffid".into()], damage: 0.0, damage_type: "minecraft:mob_attack".into(),
                        source: eid, effect: Some(("minecraft:poison".into(), 80, 1)), kb: 0.0, airborne: false });
                }
                if st.ia == 100 { shield_living(host, e, "minecraft:resistance", 250, 10); }
                if st.ia == 600 { st.ia = 0; }
            }
        }
        "rhyno_beetle" => {
            if let Some((_, _, tp, _)) = target {
                st.ia += 1;
                let eid = e.id();
                let Some((_, dir)) = crate::look(host, e) else { return; };
                match st.ia {
                    125 => {
                        shield_living(host, e, "minecraft:regeneration", 240, 3);
                        let _ = level.play_sound(host, "minecraft:entity.generic.explode", pos, SoundSource::Hostile, 1.0, 1.0);
                        if let Some(list) = level.entities_in(host, [pos[0] - 7.5, pos[1] - 7.5, pos[2] - 7.5], [pos[0] + 7.5, pos[1] + 7.5, pos[2] + 7.5]) {
                            for en in list {
                                if en.kind(host).map(|k| k.id(host) == "minecraft:player").unwrap_or(false) {
                                    let _ = en.set_velocity(host, [0.0, 2.0, 0.0]);
                                }
                            }
                        }
                    }
                    250 => {
                        schedule(12, Act::Explode { dim: dim.into(), pos, source: Some(eid), radius: 5.0, break_blocks: true });
                        schedule(12, Act::MobVelocity { dim: dim.into(), eid, set: true, vel: [0.0, 1.0, 0.0] });
                    }
                    345 => {
                        schedule(27, Act::MobVelocity { dim: dim.into(), eid, set: true, vel: [dir[0] * 10.0, dir[1] * 10.0, dir[2] * 10.0] });
                        // rush: resistance + 8 consecutive small explosions
                        st.cd2 = 8;
                    }
                    435 => { st.ia = 0; }
                    _ => {}
                }
                if st.cd2 > 0 && st.ia >= 345 && st.ia < 435 && st.ticks % 2 == 0 {
                    st.cd2 -= 1;
                    shield_living(host, e, "minecraft:resistance", 160, 4);
                    run_action(host, Act::Explode { dim: dim.into(), pos, source: Some(eid), radius: 2.0, break_blocks: false });
                }
            }
        }
        "wtf" => {
            if rand_f64() < 0.0005 {
                let (bx, by, bz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
                for x in -3..=3 { for y in -1..=1 { for z in -3..=3 {
                    let b = block_at(host, level, [bx + x, by + y, bz + z]);
                    if b == "minecraft:stone" || b == "minecraft:deepslate" {
                        place(host, level, [bx + x, by + y, bz + z], "minecraft:air");
                    }
                }}}
                let _ = level.play_sound(host, "minecraft:entity.player.burp", pos, SoundSource::Hostile, 1.0, 1.0);
            }
        }
        "caterkiller" => {
            if let Some((_, _, tp, _)) = target {
                st.ia += 1;
                let bullets = |st_ia: i32| -> (i32, f64, i32) {
                    match st_ia {
                        50 => (5, 5.0, 0),
                        150 => (5, 1.0, 5),
                        200 => (3, 5.0, 5),
                        _ => (0, 0.0, 0),
                    }
                };
                let (n, dmg, pierce) = bullets(st.ia);
                if n > 0 {
                    for k in 0..n {
                        shoot_at(host, dim, e, "orespawn:cobweb_bullet", tp, 3.0, 5.0, dmg, 1, pierce, 100, "minecraft:entity.arrow.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 100 { shield_living(host, e, "minecraft:regeneration", 120, 5); }
                if st.ia == 250 { st.ia = 0; }
            }
        }
        "spit_bug" => {
            if e.is_alive(host).unwrap_or(false) && st.main_cd <= 0 && rand_f64() < 0.025 && st.cd1 <= 0 {
                st.main_cd = 20;
                st.cd1 = rand_range_i32(90, 120);
                let eid = e.id();
                schedule(1, Act::Heal { dim: dim.into(), eid, effect: "minecraft:slowness".into(), dur: 20, amp: 100 });
                if let Some((_, te, tp, _)) = target {
                    let tk = te.kind(host).map(|k| k.id(host).to_owned()).unwrap_or_default();
                    if tk != "orespawn:jumpy_bug" && tk != "orespawn:spit_bug" {
                        if let Some(m) = host.mob(e) { let _ = m.look_at(host, [tp[0], tp[1], tp[2]]); }
                        // rotation update may need a tick; schedule shots slightly later
                        if rand_f64() < 0.35 {
                            for k in 0..3 {
                                let inacc = rand_range_f64(-25.0, 25.0) as f32;
                                shoot_at(host, dim, e, "orespawn:spit", tp, 2.4, inacc, 1.5, 1, 1, 0, "minecraft:entity.item.pickup", 1 + (k * 2) as i64);
                            }
                        } else {
                            let inacc = rand_range_f64(-5.0, 5.0) as f32;
                            shoot_at(host, dim, e, "orespawn:spit", tp, 2.4, inacc, 1.5, 1, 1, 0, "minecraft:entity.item.pickup", 1);
                        }
                    }
                }
            }
        }
        "the_king" => {
            if let Some((_, _, tp, dist)) = target {
                st.ia += 1;
                if st.ia >= 50 && st.ia < 100 && st.ia % 3 == 0 {
                    for k in 0..20 {
                        shoot_at(host, dim, e, "orespawn:mothraf_ireabl", tp, 8.0, 1.0, 6.0, 1, 0, 100, "minecraft:entity.blaze.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 100 {
                    let eid = e.id();
                    run_action(host, Act::AoE { dim: dim.into(), pos: tp, radius: 12.5,
                        exclude: vec!["orespawn:the_king".into()], damage: 40.0, damage_type: "minecraft:generic".into(),
                        source: eid, effect: None, kb: 0.0, airborne: false });
                }
                if st.ia >= 150 && st.ia < 200 && st.ia % 3 == 0 {
                    for k in 0..15 {
                        shoot_at(host, dim, e, "orespawn:nnh", tp, 5.0, 10.0, 5.0, 1, 5, 100, "minecraft:entity.arrow.shoot", (k * 3) as i64);
                    }
                }
                if st.ia >= 200 && st.ia < 250 && st.ia % 3 == 0 {
                    for k in 0..5 {
                        shoot_at(host, dim, e, "orespawn:explode", tp, 5.0, 10.0, 5.0, 1, 5, 100, "minecraft:entity.arrow.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 250 { st.ia = 0; }
                if st.ranged <= 0 && dist <= 250.0 {
                    st.ranged = 45;
                    shoot_at(host, dim, e, "orespawn:mothraf_ireabl", tp, 2.0, 12.0, 3.0, 1, 0, 0, "minecraft:entity.blaze.shoot", 0);
                }
            }
        }
        "mobzilla" => {
            // player collision: 16 generic + 40 ticks later random knockback
            if let Some(list) = level.entities_in(host, [pos[0] - 2.5, pos[1] - 1.0, pos[2] - 2.5], [pos[0] + 2.5, pos[1] + 4.0, pos[2] + 2.5]) {
                for en in list {
                    if en.id() == id { continue; }
                    if en.kind(host).map(|k| k.id(host) == "minecraft:player").unwrap_or(false) {
                        if en.hurt(host, "minecraft:generic", 16.0, Some(e), Some(e)).unwrap_or(false) {
                            let pid = en.id();
                            let v = [rand_range_f64(1.0, 3.0), rand_range_f64(0.1, 1.0), rand_range_f64(1.0, 3.0)];
                            schedule(40, Act::MobVelocity { dim: dim.into(), eid: pid, set: true, vel: v });
                        }
                    }
                }
            }
            if let Some((_, _, tp, _)) = target {
                st.ia += 1;
                let eid = e.id();
                if st.ia == 25 {
                    let (bx, by, bz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
                    for x in -11..=11 { for y in -4..=4 { for z in -11..=11 {
                        if block_at(host, level, [bx + x, by + y, bz + z]) == "minecraft:grass_block" {
                            place(host, level, [bx + x, by + y, bz + z], "minecraft:air");
                        }
                    }}}
                }
                if st.ia >= 50 && st.ia < 100 && st.ia % 3 == 0 {
                    for k in 0..10 {
                        shoot_at(host, dim, e, "orespawn:mothraf_ireabl", tp, 5.0, 1.0, 6.0, 1, 0, 100, "minecraft:entity.blaze.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 100 {
                    run_action(host, Act::AoE { dim: dim.into(), pos: tp, radius: 4.0,
                        exclude: vec!["orespawn:mobzilla".into()], damage: 15.0, damage_type: "minecraft:generic".into(),
                        source: eid, effect: None, kb: 0.0, airborne: false });
                }
                if st.ia >= 165 && st.ia < 235 && st.ia % 3 == 0 {
                    for k in 0..5 {
                        shoot_at(host, dim, e, "orespawn:nnh", tp, 1.0, 10.0, 5.0, 1, 5, 100, "minecraft:entity.arrow.shoot", (k * 3) as i64);
                    }
                }
                if st.ia == 235 {
                    for i in 0..3 {
                        let p = [pos[0] + rand_range_f64(-4.0, 4.0), pos[1] + rand_range_f64(-2.0, 2.0), pos[2] + rand_range_f64(-4.0, 4.0)];
                        schedule(i * 2, Act::Explode { dim: dim.into(), pos: p, source: Some(eid), radius: 8.0, break_blocks: true });
                    }
                }
                if st.ia == 265 { st.ia = 0; }
            }
        }
        "robo_gunner" => {
            if let Some((_, _, tp, dist)) = target {
                if st.ranged <= 0 && dist <= 20.0 {
                    st.ranged = 50;
                    shoot_at(host, dim, e, "orespawn:robogunnercharge", tp, 2.4, 12.0, 5.0, 1, 0, 100, "minecraft:entity.firework_rocket.launch", 0);
                }
            }
        }
        "robo_sniper" => {
            if let Some((_, _, tp, dist)) = target {
                if st.ranged <= 0 && dist <= 20.0 {
                    st.ranged = 20;
                    shoot_at(host, dim, e, "orespawn:robo_sniper_laser_charge", tp, 2.0, 12.0, 3.0, 1, 0, 100, "minecraft:entity.firework_rocket.launch", 0);
                }
            }
        }
        "attack_squid" | "water_dragon" | "passivesquid" => {
            if let Some((_, _, tp, dist)) = target {
                let (interval, radius) = match name {
                    "attack_squid" => (100, 20.0),
                    "water_dragon" => (80, 25.0),
                    _ => (100, 20.0),
                };
                if st.ranged <= 0 && dist <= radius {
                    st.ranged = interval;
                    shoot_at(host, dim, e, "orespawn:water_charge", tp, 2.0, 12.0, 2.0, 0, 0, 0, "minecraft:entity.generic.splash", 0);
                }
            }
        }
        "the_kraken" => {
            if let Some((_, _, tp, dist)) = target {
                if st.ranged <= 0 && dist <= 230.0 {
                    st.ranged = 20;
                    shoot_at(host, dim, e, "orespawn:kraklightning", tp, 10.0, 12.0, 3.0, 0, 0, 0, "minecraft:entity.lightning_bolt.thunder", 0);
                }
            }
        }
        "laser" => {
            let owner = if st.owner != 0 { host.entity(st.owner) } else { None };
            let mut len = 50;
            if let Some(o) = owner {
                if !o.is_alive(host).unwrap_or(false) && !st.turn_off {
                    st.turn_off = true;
                    st.max_life = st.life.saturating_sub(1);
                }
                if let Some(op) = o.position(host) {
                    let rot = o.rotation(host).unwrap_or([0.0, 0.0]);
                    let (_, dir) = crate::look(host, o).unwrap_or(([0.0; 3], [0.0, 0.0, 1.0]));
                    let eye = o.eye_position(host).unwrap_or(op);
                    let lp = [op[0] + dir[0] * 1.6, eye[1], op[2] + dir[2] * 1.6];
                    let _ = e.teleport_to(host, lp, None);
                    let _ = e.set_rotation(host, rot[0], rot[1]);
                    st.x = lp[0]; st.y = lp[1]; st.z = lp[2];
                    // compute unobstructed length along look
                    let mut l = 0;
                    for step in 0..40 {
                        let p = [lp[0] + dir[0] * (step as f64) * 4.0, lp[1] + dir[1] * (step as f64) * 4.0, lp[2] + dir[2] * (step as f64) * 4.0];
                        let b = block_at(host, level, [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]);
                        if !is_air_id(&b) && !is_liquid_id(&b) { l = step * 4 + 4; break; }
                        l = (step + 1) * 4;
                    }
                    len = l;
                    if st.ticks % 2 == 0 { st.life += 1; }
                    if st.ticks % 20 == 0 {
                        let _ = level.play_sound(host, "minecraft:block.beacon.activate", pos, SoundSource::Hostile, 1.0, 1.0);
                    }
                    if st.life >= 1 && st.life <= st.max_life {
                        let seg = (st.laser_len.max(1) as f64) / 10.0;
                        for step in 0..10 {
                            let t = seg * step as f64;
                            let sp = [lp[0] + dir[0] * t, lp[1] + dir[1] * t, lp[2] + dir[2] * t];
                            if let Some(list) = level.entities_in(host, [sp[0] - 2.0, sp[1] - 2.0, sp[2] - 2.0], [sp[0] + 2.0, sp[1] + 2.0, sp[2] + 2.0]) {
                                for en in list {
                                    if en.id() == st.owner || en.id() == id { continue; }
                                    let _ = en.hurt(host, "minecraft:mob_attack", 20.0, Some(e), owner.or(Some(e)));
                                    if rand_f64() < 0.5 {
                                        if let Some(v) = en.velocity(host) {
                                            let _ = en.set_velocity(host, [v[0] + dir[0] * 2.0, v[1] + dir[1] * 2.0, v[2] + dir[2] * 2.0]);
                                        }
                                    }
                                }
                            }
                        }
                        let endp = [lp[0] + dir[0] * len as f64, lp[1] + dir[1] * len as f64, lp[2] + dir[2] * len as f64];
                        // terminal explosion is throttled: original triggers when life hits max_life-1 region; do at end of lifetime
                        if st.life == st.max_life.saturating_sub(1) {
                            run_action(host, Act::Explode { dim: dim.into(), pos: endp, source: Some(st.owner as u32), radius: 4.0, break_blocks: false });
                        }
                    }
                    if st.life > st.max_life + 2 {
                        let _ = e.discard(host);
                    }
                }
            } else {
                // orphan laser cleans up
                let _ = e.discard(host);
            }
            st.laser_len = len;
        }
        "earthquake" => {
            let (_, dir) = crate::look(host, e).unwrap_or(([0.0; 3], [0.0, 0.0, 1.0]));
            let front = [pos[0] + dir[0] * 3.0, pos[1], pos[2] + dir[2] * 3.0];
            let fb = block_at(host, level, [front[0].floor() as i32, front[1].floor() as i32, front[2].floor() as i32]);
            let v = e.velocity(host).unwrap_or([0.0, 0.0, 0.0]);
            let horiz = if !is_air_id(&fb) && !is_liquid_id(&fb) {
                [v[0], 1.0, v[2]]
            } else {
                let below2 = [pos[0], pos[1] - 2.0, pos[2]];
                let b = block_at(host, level, [below2[0].floor() as i32, below2[1].floor() as i32, below2[2].floor() as i32]);
                if is_air_id(&b) || is_liquid_id(&b) { [-dir[0] * 0.4, -1.0, -dir[2] * 0.4] } else { [0.0, 0.0, 0.0] }
            };
            if !is_air_id(&fb) && !is_liquid_id(&fb) { let _ = e.set_velocity(host, horiz); } else { let _ = e.set_velocity(host, horiz); }
            // damage sphere around self
            if let Some(list) = level.entities_in(host, [pos[0] - 3.0, pos[1] - 2.0, pos[2] - 3.0], [pos[0] + 3.0, pos[1] + 2.0, pos[2] + 3.0]) {
                for en in list {
                    if en.id() == id || en.id() == st.owner { continue; }
                    let Some(ep) = en.position(host) else { continue; };
                    let dx = (ep[0] - pos[0]) / 3.0; let dy = (ep[1] - pos[1]) / 2.0; let dz = (ep[2] - pos[2]) / 3.0;
                    if dx * dx + dy * dy + dz * dz <= 1.0 {
                        let owner_e = host.entity(st.owner);
                        let _ = en.hurt(host, "minecraft:mob_attack", 25.0, Some(e), owner_e.or(Some(e)));
                        if let Some(v) = en.velocity(host) { let _ = en.set_velocity(host, [v[0] * 1.2, v[1], v[2] * 1.2]); }
                    }
                }
            }
            // dig hemisphere below
            let (bx, by, bz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
            for x in -3..=3 { for z in -3..=3 {
                if x * x + z * z > 9 { continue; }
                let hide = if st.owner != 0 {
                    let ok = host.entity(st.owner).and_then(|oe| oe.kind(host)).map(|k| {
                        let k = k.id(host);
                        !(k == "orespawn:robo_gunner" || k == "orespawn:robo_pounder" || k == "orespawn:robo_sniper")
                    }).unwrap_or(false);
                    ok
                } else { true };
                if !hide { continue; }
                for y in 0..=2 {
                    let p = [bx + x, by - y - 1, bz + z];
                    if rand_f64() < 0.1 { continue; }
                    place(host, level, p, "minecraft:air");
                }
            }}
            st.remaining += 1;
            if st.remaining >= 60 { let _ = e.discard(host); }
        }
        "bomb" => {
            st.remaining -= 1;
            if st.remaining <= 0 {
                run_action(host, Act::ClearSphere { dim: dim.into(), pos, radius: 15 });
                run_action(host, Act::Explode { dim: dim.into(), pos, source: Some(id), radius: 12.0, break_blocks: true });
                let _ = e.discard(host);
            }
        }
        "emperorscorpionface" => tick_emperor_face(host, e, &mut st),
        "emperor_scorpion" => tick_emperor(host, dim, level, e, pos, &mut st),
        "robo_jeffery" => {
            if rand_f64() < 0.1 { shield_living(host, e, "minecraft:regeneration", 60, 2); }
            let tinfo = target.as_ref().map(|(_, te, tp, d)| (te.id(), *tp, *d));
            let eid = e.id();
            if st.main_cd <= 0 {
                // Jet Slam -> 3 Earthquakes
                if rand_f64() < 0.01 && st.cd2 <= 0 {
                    st.main_cd = 60;
                    st.cd2 = rand_range_i32(290, 400);
                    schedule(1, Act::Heal { dim: dim.into(), eid, effect: "minecraft:slowness".into(), dur: 25, amp: 100 });
                    for (i, off) in [0.0f32, 25.0, -25.0].iter().enumerate() {
                        schedule(16 + i as i64 * 1, Act::SpawnEarthquake { dim: dim.into(), pos, owner: eid, yaw_offset: *off });
                    }
                    let _ = level.play_sound(host, "minecraft:entity.generic.explode", pos, SoundSource::Hostile, 1.0, 1.0);
                }
                // Laser Eye
                if rand_f64() < 0.01 && st.main_cd <= 0 {
                    if let Some((_, tp, dist)) = tinfo {
                        if dist >= 5.0 && st.cd3 <= 0 {
                            st.main_cd = 100;
                            st.cd3 = rand_range_i32(250, 400);
                            shield_living(host, e, "minecraft:slowness", 90, 100);
                            let _ = level.play_sound(host, "minecraft:entity.generic.explode", [pos[0], pos[1] + 2.0, pos[2]], SoundSource::Hostile, 1.0, 1.0);
                            schedule(21, Act::MobVelocity { dim: dim.into(), eid, set: false, vel: [0.0, 0.0, 0.0] });
                            schedule(22, Act::SpawnLaser { dim: dim.into(), owner: eid, pos: [pos[0], pos[1] + 2.0, pos[2]], yaw: e.rotation(host).map(|r| r[0]).unwrap_or(0.0), pitch: e.rotation(host).map(|r| r[1]).unwrap_or(0.0), max_life: 15 });
                        }
                    }
                }
                // Prepulsed Uppercut
                if let Some((_, _, dist)) = tinfo {
                    if dist <= 6.0 && st.main_cd <= 0 && rand_f64() < 0.02 && st.cd1 <= 0 {
                        st.main_cd = 40;
                        st.cd1 = rand_range_i32(80, 200);
                        let _ = level.play_sound(host, "minecraft:entity.generic.explode", pos, SoundSource::Hostile, 1.0, 1.0);
                        schedule(16, Act::JeffSlash { dim: dim.into(), eid });
                    }
                }
                // Jet Barrage
                if let Some((_, _, dist)) = tinfo {
                    if dist <= 8.0 && st.main_cd <= 0 && rand_f64() < 0.025 && st.cd4 <= 0 {
                        st.main_cd = 40;
                        st.cd4 = rand_range_i32(180, 250);
                        let _ = level.play_sound(host, "minecraft:block.amethyst_block.resonate", pos, SoundSource::Hostile, 1.0, 1.0);
                        schedule(10, Act::JeffBarrage { dim: dim.into(), eid, tick: 0, phase: 0 });
                    }
                }
            }
        }
        "easter_bunny" => {
            let r = rand_range_i32(1, 51);
            if st.ticks > 300 {
                let names: [&str; 51] = ["apple_cow","golden_apple_cow","enchanted_golden_apple_cow","butterfly","duck","scorpion","moth","mothra","mantis","mobzilla","red_ant","trex","robo_sniper","attack_squid","robo_gunner","hercules_beetle","the_kraken","robo_pounder","stink_bug","water_dragon","rainbow_ant","robo_jeffery","brown_ant","wasp","easter_bunny","bomb_bot","termite","irukanji","peacock","rotator","crystal_apple_cow","dungeon_beast","the_king","large_worm","triffid","wtf","bird","platypus","unstable_ant","emperor_scorpion","ent","ent_minion","rainbow_crab","basilisc","nightmare","rat","alien","sea_monster","rhyno_beetle","vortex","dimetrodon"];
                let idx = (r - 1).clamp(0, 50) as usize;
                for _ in 0..rand_range_i32(1, 3) {
                    let item = format!("orespawn:{}_spawn_egg", names[idx]);
                    drop_item(host, level, pos, &item, 1, 10);
                }
            }
        }
        "hover_board" => {}
        _ => {}
    }
    // ranged cd decrement
    if st.ranged > 0 { st.ranged -= 1; }
    {
        let mut g = states().lock().unwrap();
        if let Some(s) = g.get_mut(&id) { *s = st; }
    }
}

// ---------------- Hurt hooks (original *IsHurt procedures) ----------------
pub fn on_mob_hurt(host: &mut dyn ServerHost, level: LevelRef, e: EntityRef, name: &str, pos: [f64; 3]) {
    match name {
        "stink_bug" => {
            if let Some(att) = host.living(e).and_then(|l| l.last_attacker(host)) {
                if let Some(l) = host.living(att) {
                    add_effect(host, l, "minecraft:nausea", 500, 2, false, false);
                }
            }
        }
        "triffid" => {
            let l = host.living(e);
            let has_res = l.map(|x| has_eff(host, x, "minecraft:resistance")).unwrap_or(false);
            if !has_res && rand_f64() < 0.1 {
                shield_living(host, e, "minecraft:resistance", 35, 100);
                shield_living(host, e, "minecraft:regeneration", 35, 3);
            }
        }
        "hover_board" => {
            let _ = e.discard(host);
            drop_item(host, level, pos, "orespawn:hover", 1, 10);
        }
        _ => {}
    }
}
