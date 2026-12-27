//! Original OreSpawn (Craziness Awakened 5.1.1) GeckoLib geometry renderer.
//! Draws the original Bedrock models, original textures and original animations via the Wasm
//! entity renderer API, replacing the template mob renderer completely.

use mod_api::*;
use std::sync::{Arc, OnceLock};
use crate::mobs_data::{MobDef, MOBS};

const BIN: &[u8] = include_bytes!("../assets/orespawn/geo.bin");

#[derive(Clone)]
pub struct Face { pub u: [f32; 4], pub flip: u8 }
#[derive(Clone)]
pub struct Cube {
    pub o: [f32; 3], pub s: [f32; 3], pub inflate: f32,
    pub pivot: [f32; 3], pub rot: [f32; 3], pub mirror: bool,
    pub faces: [Face; 6],
}
#[derive(Clone)]
pub struct Bone { pub name: String, pub parent: i16, pub pivot: [f32; 3], pub rot: [f32; 3], pub cubes: Vec<Cube>, pub children: Vec<usize> }
#[derive(Clone)]
pub struct Keys { pub kind: u8, pub keys: Vec<(f32, [f32; 3])> }
#[derive(Clone)]
pub struct AnimBone { pub name: String, pub tracks: Vec<Keys> }
#[derive(Clone)]
pub struct Anim { pub name: String, pub length: f32, pub looping: bool, pub bones: Vec<AnimBone> }
#[derive(Clone)]
pub struct Model { pub name: String, pub bones: Vec<Bone>, pub anims: Vec<Anim> }
pub struct GeoData { pub models: Vec<Model> }

struct Cur<'a> { b: &'a [u8], p: usize }
impl<'a> Cur<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] { let s = &self.b[self.p..self.p + n]; self.p += n; s }
    fn u8(&mut self) -> u8 { self.take(1)[0] }
    fn u16(&mut self) -> u16 { u16::from_le_bytes(self.take(2).try_into().unwrap()) }
    fn i16(&mut self) -> i16 { i16::from_le_bytes(self.take(2).try_into().unwrap()) }
    fn f32(&mut self) -> f32 { f32::from_le_bytes(self.take(4).try_into().unwrap()) }
    fn v3(&mut self) -> [f32; 3] { [self.f32(), self.f32(), self.f32()] }
    fn s(&mut self) -> String { let n = self.u8() as usize; String::from_utf8_lossy(self.take(n)).into_owned() }
}

fn parse() -> GeoData {
    let mut c = Cur { b: BIN, p: 4 };
    let n = c.u16() as usize;
    let mut models = Vec::with_capacity(n);
    for _ in 0..n {
        let name = c.s();
        let _tw = c.u16(); let _th = c.u16();
        let nb = c.u16() as usize;
        let mut bones = Vec::with_capacity(nb);
        for _ in 0..nb {
            let bname = c.s();
            let parent = c.i16();
            let pivot = c.v3(); let rot = c.v3();
            let nc = c.u16() as usize;
            let mut cubes = Vec::with_capacity(nc);
            for _ in 0..nc {
                let o = c.v3(); let s = c.v3(); let inflate = c.f32();
                let cpivot = c.v3(); let crot = c.v3(); let mirror = c.u8() != 0;
                let mut faces: [Face; 6] = std::array::from_fn(|_| Face { u: [0.0; 4], flip: 0 });
                for f in faces.iter_mut() {
                    f.u = [c.f32(), c.f32(), c.f32(), c.f32()];
                    f.flip = c.u8();
                }
                cubes.push(Cube { o, s, inflate, pivot: cpivot, rot: crot, mirror, faces });
            }
            bones.push(Bone { name: bname, parent, pivot, rot, cubes, children: Vec::new() });
        }
        for i in 0..bones.len() {
            let p = bones[i].parent;
            if p >= 0 && (p as usize) < bones.len() { bones[p as usize].children.push(i); }
        }
        let na = c.u16() as usize;
        let mut anims = Vec::with_capacity(na);
        for _ in 0..na {
            let aname = c.s(); let length = c.f32(); let looping = c.u8() != 0;
            let nab = c.u16() as usize;
            let mut abones = Vec::with_capacity(nab);
            for _ in 0..nab {
                let bname = c.s(); let nt = c.u8() as usize;
                let mut tracks = Vec::with_capacity(nt);
                for _ in 0..nt {
                    let kind = c.u8(); let nk = c.u16() as usize;
                    let mut keys = Vec::with_capacity(nk);
                    for _ in 0..nk { let t = c.f32(); let v = c.v3(); keys.push((t, v)); }
                    tracks.push(Keys { kind, keys });
                }
                abones.push(AnimBone { name: bname, tracks });
            }
            anims.push(Anim { name: aname, length, looping, bones: abones });
        }
        models.push(Model { name, bones, anims });
    }
    GeoData { models }
}

pub fn data() -> &'static GeoData {
    static D: OnceLock<GeoData> = OnceLock::new();
    D.get_or_init(parse)
}

fn model_index(name: &str) -> usize {
    data().models.iter().position(|m| m.name == name).unwrap_or(0)
}

struct GeoRenderer { def: &'static MobDef, model: usize }

const CORNERS: [[[f32; 3]; 4]; 6] = [
    // down (-y)
    [[0.0, 0.0, 1.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]],
    // up (+y)
    [[0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 0.0]],
    // north (-z)
    [[1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    // south (+z)
    [[0.0, 1.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
    // west (-x)
    [[0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0]],
    // east (+x)
    [[1.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
];

fn sample(keys: &[(f32, [f32; 3])], time: f32) -> Option<[f32; 3]> {
    if keys.is_empty() { return None; }
    if time <= keys[0].0 { return Some(keys[0].1); }
    let last = keys[keys.len() - 1];
    if time >= last.0 { return Some(last.1); }
    for w in keys.windows(2) {
        let a = w[0]; let b = w[1];
        if time >= a.0 && time <= b.0 {
            let dt = (b.0 - a.0).max(1.0e-6);
            let t = (time - a.0) / dt;
            return Some([
                a.1[0] + (b.1[0] - a.1[0]) * t,
                a.1[1] + (b.1[1] - a.1[1]) * t,
                a.1[2] + (b.1[2] - a.1[2]) * t,
            ]);
        }
    }
    Some(last.1)
}

fn pose_for<'a>(anim: Option<&'a Anim>, bone: &str, time: f32) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let mut rot = [0.0; 3]; let mut pos = [0.0; 3]; let mut scl = [1.0; 3];
    if let Some(a) = anim {
        if let Some(ab) = a.bones.iter().find(|b| b.name == bone) {
            for tr in &ab.tracks {
                if let Some(v) = sample(&tr.keys, time) {
                    match tr.kind {
                        0 => { rot[0] += v[0]; rot[1] += v[1]; rot[2] += v[2]; }
                        1 => { pos = v; }
                        2 => { scl = v; }
                        _ => {}
                    }
                }
            }
        }
    }
    (rot, pos, scl)
}

fn rot_xyz(draw: &mut dyn BlockEntityDrawContext, rot: [f32; 3]) {
    let z = [0.0, 0.0, 0.0];
    let rz = rot[2]; let ry = -rot[1]; let rx = -rot[0];
    if rz.abs() > 1.0e-4 { draw.rotate_about([0.0, 0.0, 1.0], rz, z); }
    if ry.abs() > 1.0e-4 { draw.rotate_about([0.0, 1.0, 0.0], ry, z); }
    if rx.abs() > 1.0e-4 { draw.rotate_about([1.0, 0.0, 0.0], rx, z); }
}

fn draw_bone_tex(
    tex: &str,
    model: &Model, idx: usize, parent_pivot: [f32; 3],
    anim: Option<&Anim>, time: f32, cow_swing: f32,
    draw: &mut dyn BlockEntityDrawContext,
) {
    let bone = &model.bones[idx];
    let (ar, ap, asc) = pose_for(anim, &bone.name, time);
    let mut rot = [bone.rot[0] + ar[0], bone.rot[1] + ar[1], bone.rot[2] + ar[2]];
    if model.name == "cow" && bone.name.starts_with("leg") {
        let sign = if bone.name == "leg0" || bone.name == "leg3" { 1.0 } else { -1.0 };
        rot[0] += cow_swing * sign;
    }
    // GeckoLib's Bedrock->Minecraft conversion: X is mirrored, bone rotation is
    // (-X, -Y, +Z), and rotations are applied Z, Y, X.
    let dx = -(bone.pivot[0] - parent_pivot[0]) / 16.0 - ap[0] / 16.0;
    let dy = (bone.pivot[1] - parent_pivot[1]) / 16.0 + ap[1] / 16.0;
    let dz = (bone.pivot[2] - parent_pivot[2]) / 16.0 + ap[2] / 16.0;
    draw.push();
    draw.translate([dx, dy, dz]);
    rot_xyz(draw, rot);
    if (asc[0] - 1.0).abs() > 1.0e-4 || (asc[1] - 1.0).abs() > 1.0e-4 || (asc[2] - 1.0).abs() > 1.0e-4 {
        draw.scale([asc[0].max(0.001), asc[1].max(0.001), asc[2].max(0.001)]);
    }
    let bp = [bone.pivot[0] / 16.0, bone.pivot[1] / 16.0, bone.pivot[2] / 16.0];
    for cube in &bone.cubes {
        let inf = cube.inflate / 16.0;
        let x0 = -(cube.o[0] + cube.s[0]) / 16.0 + bp[0] - inf;
        let y0 = cube.o[1] / 16.0 - bp[1] - inf;
        let z0 = cube.o[2] / 16.0 - bp[2] - inf;
        let x1 = x0 + cube.s[0] / 16.0 + inf * 2.0;
        let y1 = y0 + cube.s[1] / 16.0 + inf * 2.0;
        let z1 = z0 + cube.s[2] / 16.0 + inf * 2.0;
        let has_crot = cube.rot[0].abs() > 1.0e-4 || cube.rot[1].abs() > 1.0e-4 || cube.rot[2].abs() > 1.0e-4;
        // Cube pivot in this bone's pivot-local frame (X mirrored like GeckoLib).
        let cp = [
            (-cube.pivot[0] + bone.pivot[0]) / 16.0,
            (cube.pivot[1] - bone.pivot[1]) / 16.0,
            (cube.pivot[2] - bone.pivot[2]) / 16.0,
        ];
        if has_crot {
            draw.push();
            if cp[0] != 0.0 || cp[1] != 0.0 || cp[2] != 0.0 { draw.translate(cp); }
            rot_xyz(draw, cube.rot);
            if cp[0] != 0.0 || cp[1] != 0.0 || cp[2] != 0.0 { draw.translate([-cp[0], -cp[1], -cp[2]]); }
        }
        for fi in 0..6 {
            let base_corners = &CORNERS[fi];
            let face = &cube.faces[fi];
            let mut q = [[0.0f32; 3]; 4];
            for k in 0..4 {
                let unit = base_corners[k];
                q[k] = [
                    if unit[0] > 0.5 { x1 } else { x0 },
                    if unit[1] > 0.5 { y1 } else { y0 },
                    if unit[2] > 0.5 { z1 } else { z0 },
                ];
            }
            let mut u0 = face.u[0] * 16.0; let mut v0 = face.u[1] * 16.0;
            let mut u1 = face.u[2] * 16.0; let mut v1 = face.u[3] * 16.0;
            // Flip UV coordinates, never the geometry corners: swapping corners
            // reverses the winding and back-face culling then drops the face.
            if face.flip & 1 != 0 { std::mem::swap(&mut u0, &mut u1); }
            if face.flip & 2 != 0 { std::mem::swap(&mut v0, &mut v1); }
            if cube.mirror { std::mem::swap(&mut u0, &mut u1); }
            let _ = draw.quad(tex, q, [u0, v0, u1, v1], 0xFFFFFF);
        }
        if has_crot {
            draw.pop();
        }
    }
    for &ci in &bone.children {
        draw_bone_tex(tex, model, ci, bone.pivot, anim, time, cow_swing, draw);
    }
    draw.pop();
}

impl EntityRenderer for GeoRenderer {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        let Some(l) = entity.living.as_ref() else { return Ok(()); };
        let model = &data().models[self.model];
        let sc = self.def.scale * l.scale * l.age_scale;
        if !(sc.is_finite() && sc > 0.0) { return Ok(()); }
        let walking = l.walk_animation_speed > 0.02 && l.walk_animation_pos.abs() > 0.05;
        let mut anim: Option<&Anim> = None;
        let mut time = 0.0f32;
        let mut anim_len = 1.0f32;
        if !model.anims.is_empty() {
            let mut walk = model.anims.iter().find(|a| a.name.to_ascii_lowercase().contains("walk"));
            let mut idle = model.anims.iter().find(|a| a.name.to_ascii_lowercase().contains("idle"));
            // The original LargeWorm burrows with `idle` (root y -15); drawn from
            // the surface `CloseIdle` is the visible form of the same worm.
            if model.name == "large_worm.geo.json" {
                let close = model.anims.iter().find(|a| a.name == "CloseIdle");
                if close.is_some() { idle = close; walk = close; }
            }
            let chosen = if walking { walk.or(idle).unwrap_or(&model.anims[0]) } else { idle.or(walk).unwrap_or(&model.anims[0]) };
            anim = Some(chosen);
            let len = chosen.length.max(0.001);
            anim_len = len;
            if chosen.looping {
                time = if walking {
                    let ph = (l.walk_animation_pos.abs() / 6.2831853).fract();
                    ph * len * 2.0
                } else {
                    (entity.age / 20.0).rem_euclid(len)
                };
            } else {
                time = if walking { (l.walk_animation_pos.abs() / 3.0).min(len) } else { 0.0 };
            }
        }
        let mut ground = if self.def.flying { 0.0 } else {
            crate::ground_data::offset(
                &model.name,
                anim.map(|a| a.name.as_str()).unwrap_or(""),
                time / anim_len,
            )
        };
        if !ground.is_finite() { ground = 0.0; }
        draw.push();
        draw.scale([sc, sc, sc]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - l.body_rot, [0.0; 3]);
        if ground.abs() > 1.0e-5 { draw.translate([0.0, ground, 0.0]); }
        let cow_swing = if model.name == "cow" && walking {
            (l.walk_animation_pos * 0.6662).cos() * 1.4 * l.walk_animation_speed.min(1.0) * 57.29578
        } else { 0.0 };
        for (i, b) in model.bones.iter().enumerate() {
            if b.parent < 0 {
                draw_bone_tex(self.def.texture, model, i, [0.0; 3], anim, time, cow_swing, draw);
            }
        }
        draw.pop();
        Ok(())
    }
}

pub fn register_all(event: &mut RegisterEntityRenderersEvent<'_>) {
    for def in MOBS {
        let idx = model_index(def.model);
        event.renderers.register(format!("orespawn:{}", def.name), Arc::new(GeoRenderer { def, model: idx }));
    }
}