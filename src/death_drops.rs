//! 1:1 death drop procedures generated from Craziness Awakened 5.1.1 Java sources.
#![allow(unused_variables, unreachable_code)]
use super::*;
use crate::original::{drop_item, pending_delayed_drops};

pub fn drop_alien(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                    drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
                drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 15) {
                drop_item(host, level, pos, "minecraft:rotten_flesh", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "minecraft:compass", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "minecraft:map", 1, 10);
            }
        }
}

pub fn drop_apple_cow(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "minecraft:apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(2, 4) {
            drop_item(host, level, pos, "minecraft:beef", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:leather", 1, 10);
        }
}

pub fn drop_attack_squid(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        if crate::original::rand_f64() <= 0.045 {
            let (bx, by, bz) = (pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32);
            for sx in -3..28 { for sy in -3..28 { for sz in -3..28 {
                if crate::original::block_at(host, level, [bx + sx, by + sy, bz + sz]) == "orespawn:kraken_repellent" { return; }
            }}}
            let _ = level.spawn_mob(host, "orespawn:the_kraken", pos, SpawnReason::MobSummoned);
        }
}

pub fn drop_camarasaurus(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn drop_caterkiller(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "orespawn:ruby", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 3) {
                drop_item(host, level, pos, "orespawn:ruby_block", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(8, 14) {
                drop_item(host, level, pos, "minecraft:cobweb", 1, 10);
            }
        }
}

pub fn drop_duck(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        if crate::original::rand_f64() < 0.7 {
            let _ = level.spawn_mob(host, "orespawn:mad_duck", pos, SpawnReason::MobSummoned);
        }
}

pub fn drop_luckyduck(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        if crate::original::rand_f64() < 0.7 {
            let _ = level.spawn_mob(host, "orespawn:mad_duck", pos, SpawnReason::MobSummoned);
        }
}

pub fn drop_mad_duck(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        if crate::original::rand_f64() < 0.7 {
            let _ = level.spawn_mob(host, "orespawn:mad_duck", pos, SpawnReason::MobSummoned);
        }
}

pub fn drop_dungeon_beast(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "orespawn:pink_tourmaline_ingot", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(3, 8) {
            drop_item(host, level, pos, "minecraft:iron_nugget", 1, 10);
        }
}

pub fn drop_emperor_scorpion(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:diamond", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "orespawn:emperor_scorpion_scale", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 6) {
                drop_item(host, level, pos, "minecraft:diamond_ore", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:ruby", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "orespawn:amethyst_ore", 1, 10);
            }
        }
}

pub fn drop_enchanted_golden_apple_cow(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(0, 1) {
            drop_item(host, level, pos, "minecraft:enchanted_golden_apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:golden_apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(2, 4) {
            drop_item(host, level, pos, "minecraft:beef", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:leather", 1, 10);
        }
}

pub fn drop_ent(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 2) {
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:u", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "orespawn:peachy_log", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:x", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:w", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:dark_oak_log", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:mangrove_log", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(5, 10) {
                drop_item(host, level, pos, "orespawn:peachy_leaves", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(5, 10) {
                drop_item(host, level, pos, "minecraft:oak_leaves", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(5, 10) {
                drop_item(host, level, pos, "minecraft:mangrove_leaves", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 7) {
                drop_item(host, level, pos, "minecraft:apple", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "minecraft:golden_apple", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 1) {
                drop_item(host, level, pos, "minecraft:enchanted_golden_apple", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:ruby", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 4) {
                drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 5) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "orespawn:peachy_tree_sapling", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "minecraft:oak_sapling", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "minecraft:birch_sapling", 1, 10);
            }
        }
}

pub fn drop_ent_minion(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 7) {
                drop_item(host, level, pos, "minecraft:u", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "minecraft:mangrove_roots", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:oak_leaves", 1, 10);
            }
        }
}

pub fn drop_exploding_rock(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn drop_golden_apple_cow(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:golden_apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "minecraft:apple", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(2, 4) {
            drop_item(host, level, pos, "minecraft:beef", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "minecraft:leather", 1, 10);
        }
}

pub fn drop_hercules_beetle(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..12 {
            drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
        }
        for _ in 0..7 {
            drop_item(host, level, pos, "orespawn:ruby", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
        }
        for _ in 0..6 {
            drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
        }
        for _ in 0..3 {
            drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
        }
        for _ in 0..1 {
            drop_item(host, level, pos, "orespawn:ultimate_ingot", 1, 10);
        }
}

pub fn drop_jumpy_bug(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "orespawn:jumpy_bug_scale", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 3) {
                drop_item(host, level, pos, "orespawn:amethyst_block", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 6) {
                drop_item(host, level, pos, "minecraft:amethyst_shard", 1, 10);
            }
        }
}

pub fn drop_large_worm(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
        }
}

pub fn drop_mantis(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..4 {
                drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
            drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
        }
}

pub fn drop_mobzilla(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        // original: queueServerWork(20) for scales and one of two reward tables
        pending_delayed_drops(host, level, pos, 20, 0);
        let d = crate::original::rand_f64();
        if d <= 0.5 { pending_delayed_drops(host, level, pos, 20, 1); }
        else if d <= 1.0 { pending_delayed_drops(host, level, pos, 20, 2); }
}

pub fn drop_molenoid(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 6) {
                drop_item(host, level, pos, "minecraft:gold_nugget", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 3) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(0, 1) {
                drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 6) {
                drop_item(host, level, pos, "orespawn:molenoid_soil", 1, 10);
            }
        }
}

pub fn drop_mothra(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..24 { drop_item(host, level, pos, "orespawn:moth_scale", 1, 10); }
        for _ in 0..10 { let _ = level.spawn_mob(host, "orespawn:moth", pos, SpawnReason::MobSummoned); }
}

pub fn drop_nastysaurus(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "orespawn:nastysaurus_chunk", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:iron_ingot", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(4, 7) {
                drop_item(host, level, pos, "minecraft:string", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(8, 14) {
                drop_item(host, level, pos, "minecraft:rotten_flesh", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 6) {
                drop_item(host, level, pos, "minecraft:leather", 1, 10);
            }
        }
}

pub fn drop_nightmare(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 15) {
                drop_item(host, level, pos, "minecraft:rotten_flesh", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:ruby", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "orespawn:lava_eel", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "orespawn:zookeeper_shard", 1, 10);
            }
        }
}

pub fn drop_peacock(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "orespawn:peacock_feather", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(2, 5) {
            drop_item(host, level, pos, "orespawn:raw_peacock", 1, 10);
        }
}

pub fn drop_platypus(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
            drop_item(host, level, pos, "minecraft:diamond", 1, 10);
            drop_item(host, level, pos, "orespawn:platypus_tooth", 1, 10);
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "minecraft:lapis_lazuli", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(2, 6) {
            drop_item(host, level, pos, "minecraft:beef", 1, 10);
        }
}

pub fn drop_rainbow_crab(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "minecraft:diamond", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 4) {
            drop_item(host, level, pos, "minecraft:diamond_ore", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 2) {
            drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(1, 2) {
            drop_item(host, level, pos, "orespawn:ruby", 1, 10);
        }
        for _ in 0..crate::original::rand_range_i32(3, 15) {
            drop_item(host, level, pos, "orespawn:crab_meat", 1, 10);
        }
}

pub fn drop_rat(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:rat_hide", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "minecraft:iron_nugget", 1, 10);
            }
        }
}

pub fn drop_rhyno_beetle(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..26 {
        }
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 6) {
                drop_item(host, level, pos, "orespawn:amethyst_ore", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 7) {
                drop_item(host, level, pos, "minecraft:obsidian", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 1) {
                drop_item(host, level, pos, "orespawn:amethyst_block", 1, 10);
            }
        }
}

pub fn drop_robo_sniper(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:redstone_lamp", 1, 10);
        }
        for _ in 0..11 {
            drop_item(host, level, pos, "minecraft:redstone", 1, 10);
        }
        for _ in 0..3 {
            drop_item(host, level, pos, "minecraft:repeater", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "minecraft:dispenser", 1, 10);
        }
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:dropper", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "minecraft:redstone_torch", 1, 10);
        }
        for _ in 0..27 {
            drop_item(host, level, pos, "orespawn:laser_charge", 1, 10);
        }
        if crate::original::rand_f64() < 0.05 {
        }
}

pub fn drop_robo_pounder(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:redstone_lamp", 1, 10);
        }
        for _ in 0..11 {
            drop_item(host, level, pos, "minecraft:redstone", 1, 10);
        }
        for _ in 0..3 {
            drop_item(host, level, pos, "minecraft:repeater", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "minecraft:dispenser", 1, 10);
        }
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:dropper", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "minecraft:redstone_torch", 1, 10);
        }
        for _ in 0..27 {
            drop_item(host, level, pos, "orespawn:laser_charge", 1, 10);
        }
        if crate::original::rand_f64() < 0.05 {
        }
}

pub fn drop_robo_gunner(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:redstone_lamp", 1, 10);
        }
        for _ in 0..11 {
            drop_item(host, level, pos, "minecraft:redstone", 1, 10);
        }
        for _ in 0..3 {
            drop_item(host, level, pos, "minecraft:repeater", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "minecraft:dispenser", 1, 10);
        }
        for _ in 0..1 {
            drop_item(host, level, pos, "minecraft:dropper", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "minecraft:redstone_torch", 1, 10);
        }
        for _ in 0..27 {
            drop_item(host, level, pos, "orespawn:laser_charge", 1, 10);
        }
        if crate::original::rand_f64() < 0.05 {
        }
}

pub fn drop_rock(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn drop_rotator(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(2, 5) {
        }
}

pub fn drop_scorpion(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn drop_sea_monster(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(3, 15) {
                drop_item(host, level, pos, "minecraft:raw_iron", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "minecraft:iron_block", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "minecraft:iron_ingot", 1, 10);
            }
        }
}

pub fn drop_sea_viper(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "minecraft:iron_ingot", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "minecraft:iron_block", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(0, 1) {
                drop_item(host, level, pos, "minecraft:heart_of_the_sea", 1, 10);
            }
        }
}

pub fn drop_spit_bug(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 3) {
                drop_item(host, level, pos, "minecraft:amethyst_shard", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(5, 8) {
                drop_item(host, level, pos, "orespawn:acid", 1, 10);
            }
        }
}

pub fn drop_terrible_terror(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "minecraft:emerald", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "minecraft:rotten_flesh", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 3) {
                drop_item(host, level, pos, "minecraft:feather", 1, 10);
            }
        }
}

pub fn drop_the_king(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn drop_the_kraken(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..2 {
            drop_item(host, level, pos, "orespawn:amethyst_block", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "orespawn:ultimate_ingot", 1, 10);
        }
        for _ in 0..1 {
            drop_item(host, level, pos, "orespawn:uranium_block", 1, 10);
        }
        for _ in 0..3 {
            drop_item(host, level, pos, "orespawn:titanium_block", 1, 10);
        }
        for _ in 0..12 {
            drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
        }
}

pub fn drop_trex(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..7 {
            drop_item(host, level, pos, "orespawn:uranium_nugget", 1, 10);
        }
        for _ in 0..4 {
            drop_item(host, level, pos, "orespawn:titanium_nugget", 1, 10);
        }
        for _ in 0..12 {
            drop_item(host, level, pos, "minecraft:rotten_flesh", 1, 10);
        }
        for _ in 0..5 {
            drop_item(host, level, pos, "minecraft:emerald", 1, 10);
        }
        for _ in 0..6 {
            drop_item(host, level, pos, "orespawn:amethyst", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "orespawn:ruby", 1, 10);
        }
}

pub fn drop_triffid(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 6) {
                drop_item(host, level, pos, "orespawn:green_goo", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:poppy", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "minecraft:torchflower", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 6) {
                drop_item(host, level, pos, "minecraft:cornflower", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "minecraft:emerald", 1, 10);
            }
        }
}

pub fn drop_vortex(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:pink_tourmaline_ingot", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 5) {
                drop_item(host, level, pos, "orespawn:tigers_eye_ingot", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 4) {
                drop_item(host, level, pos, "orespawn:crystal_apple", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(1, 2) {
                drop_item(host, level, pos, "orespawn:kyanite", 1, 10);
            }
        }
}

pub fn drop_wtf(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(1, 6) {
                drop_item(host, level, pos, "minecraft:iron_ingot", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(3, 8) {
                drop_item(host, level, pos, "minecraft:gold_nugget", 1, 10);
            }
        }
}

pub fn drop_wasp(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..7 {
            drop_item(host, level, pos, "orespawn:butter_candy", 1, 10);
        }
        for _ in 0..16 {
            drop_item(host, level, pos, "minecraft:gold_nugget", 1, 10);
        }
        for _ in 0..2 {
            drop_item(host, level, pos, "orespawn:craziness_cube", 1, 10);
        }
}

pub fn drop_water_dragon(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..3 {
            drop_item(host, level, pos, "minecraft:iron_block", 1, 10);
        }
        for _ in 0..5 {
            drop_item(host, level, pos, "minecraft:iron_ingot", 1, 10);
        }
}

pub fn drop_whale(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {
        for _ in 0..crate::original::rand_range_i32(1, 3) {
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "orespawn:blue_fish", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "minecraft:tropical_fish", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "minecraft:salmon", 1, 10);
            }
            for _ in 0..crate::original::rand_range_i32(2, 4) {
                drop_item(host, level, pos, "minecraft:cod", 1, 10);
            }
        }
}

pub fn drop_wither_rock(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) {

}

pub fn dispatch(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3]) -> bool {
    match kind {
        "alien" => { drop_alien(host, level, kind, pos); true }
        "apple_cow" => { drop_apple_cow(host, level, kind, pos); true }
        "attack_squid" => { drop_attack_squid(host, level, kind, pos); true }
        "camarasaurus" => { drop_camarasaurus(host, level, kind, pos); true }
        "caterkiller" => { drop_caterkiller(host, level, kind, pos); true }
        "duck" => { drop_duck(host, level, kind, pos); true }
        "luckyduck" => { drop_luckyduck(host, level, kind, pos); true }
        "mad_duck" => { drop_mad_duck(host, level, kind, pos); true }
        "dungeon_beast" => { drop_dungeon_beast(host, level, kind, pos); true }
        "emperor_scorpion" => { drop_emperor_scorpion(host, level, kind, pos); true }
        "enchanted_golden_apple_cow" => { drop_enchanted_golden_apple_cow(host, level, kind, pos); true }
        "ent" => { drop_ent(host, level, kind, pos); true }
        "ent_minion" => { drop_ent_minion(host, level, kind, pos); true }
        "exploding_rock" => { drop_exploding_rock(host, level, kind, pos); true }
        "golden_apple_cow" => { drop_golden_apple_cow(host, level, kind, pos); true }
        "hercules_beetle" => { drop_hercules_beetle(host, level, kind, pos); true }
        "jumpy_bug" => { drop_jumpy_bug(host, level, kind, pos); true }
        "large_worm" => { drop_large_worm(host, level, kind, pos); true }
        "mantis" => { drop_mantis(host, level, kind, pos); true }
        "mobzilla" => { drop_mobzilla(host, level, kind, pos); true }
        "molenoid" => { drop_molenoid(host, level, kind, pos); true }
        "mothra" => { drop_mothra(host, level, kind, pos); true }
        "nastysaurus" => { drop_nastysaurus(host, level, kind, pos); true }
        "nightmare" => { drop_nightmare(host, level, kind, pos); true }
        "peacock" => { drop_peacock(host, level, kind, pos); true }
        "platypus" => { drop_platypus(host, level, kind, pos); true }
        "rainbow_crab" => { drop_rainbow_crab(host, level, kind, pos); true }
        "rat" => { drop_rat(host, level, kind, pos); true }
        "rhyno_beetle" => { drop_rhyno_beetle(host, level, kind, pos); true }
        "robo_sniper" => { drop_robo_sniper(host, level, kind, pos); true }
        "robo_pounder" => { drop_robo_pounder(host, level, kind, pos); true }
        "robo_gunner" => { drop_robo_gunner(host, level, kind, pos); true }
        "rock" => { drop_rock(host, level, kind, pos); true }
        "rotator" => { drop_rotator(host, level, kind, pos); true }
        "scorpion" => { drop_scorpion(host, level, kind, pos); true }
        "sea_monster" => { drop_sea_monster(host, level, kind, pos); true }
        "sea_viper" => { drop_sea_viper(host, level, kind, pos); true }
        "spit_bug" => { drop_spit_bug(host, level, kind, pos); true }
        "terrible_terror" => { drop_terrible_terror(host, level, kind, pos); true }
        "the_king" => { drop_the_king(host, level, kind, pos); true }
        "the_kraken" => { drop_the_kraken(host, level, kind, pos); true }
        "trex" => { drop_trex(host, level, kind, pos); true }
        "triffid" => { drop_triffid(host, level, kind, pos); true }
        "vortex" => { drop_vortex(host, level, kind, pos); true }
        "wtf" => { drop_wtf(host, level, kind, pos); true }
        "wasp" => { drop_wasp(host, level, kind, pos); true }
        "water_dragon" => { drop_water_dragon(host, level, kind, pos); true }
        "whale" => { drop_whale(host, level, kind, pos); true }
        "wither_rock" => { drop_wither_rock(host, level, kind, pos); true }
        _ => false,
    }
}