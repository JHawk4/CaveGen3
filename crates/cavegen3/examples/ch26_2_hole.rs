//! Dumps what decides the hole on Breeding Ground 2 (CH26-2) for many random seeds, one line per
//! layout, for the Breeding Ground 2 hole guide (`web/breeding-ground/`): `ch26_2_hole [n] [start]`.
//! `ch26_2_hole spots SEED...` prints where the pod, alcoves and corner spots are on a scale 1
//! map image, for the guide's pictures.
//!
//! Each line is tab-separated:
//! seed, pod-room doors, alcoves, hole, key, medal, special teki, special spots far enough from
//! the pod, special spots the hole blocks, and the closest any hole spot comes to a special spot.
//!
//! - Rooms are numbered in the order they were placed (r0 is the pod's room).
//! - Hole, key and medal are `<unit>/<spawn group>`: `a3/9` is the 4th alcove in placement order
//!   (the order the game fills alcoves in), `r1/4` the 2nd room's corner (FixObj) spot, `r1/2` one
//!   of its treasure spots.
//! - Pod-room doors are 0-3 in the room's own (unrotated) numbering; each says what is attached:
//!   `a3`, `r1`, or `w` (a hallway).
//! - Alcoves are `aN<room><door>:<contents><g if gated>`, where room/door is the room and door the
//!   alcove hangs off (`w` if it hangs off a hallway), contents H hole, K key, M gold medal,
//!   C Candypop, `-` empty.

use cavegen3::caveinfo::RoomType;
use cavegen3::layout::{Layout, SpawnObject};
use cavegen3::{GameData, Generator};
use rayon::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = GameData::bundled().unwrap();
    let ci = data.caveinfo(&data.sublevel("CH26-2").unwrap()).unwrap();
    if args.get(1).map(String::as_str) == Some("spots") {
        // Map positions for the guide's pictures, in pixels of a scale 1 image (40 per cell, 20 margin).
        for s in &args[2..] {
            spots(&Layout::generate_with(
                Generator::default(),
                u64::from_str_radix(s, 16).unwrap(),
                ci,
            ));
        }
        return;
    }
    let n: u64 = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(100_000);
    let start: u64 = args.get(2).map(|s| u64::from_str_radix(s, 16).unwrap()).unwrap_or(0x1234_5678);
    let lines: Vec<String> = (0..n)
        .into_par_iter()
        .map(|i| {
            // A cheap mix so the seeds are spread out, not consecutive.
            let seed = (start.wrapping_add(i).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as u32;
            describe(&Layout::generate_with(Generator::default(), seed as u64, ci))
        })
        .collect();
    for l in lines {
        println!("{l}");
    }
}

fn spots(l: &Layout) {
    let px = |v: f32| 20.0 + v * 40.0 / 170.0;
    println!("{:08X} {}", l.seed, describe(l));
    let ship = &l.spawnpoints[l.ship.unwrap() as usize];
    println!("  pod {:.0} {:.0} angle {:.0}", px(ship.pos[0]), px(ship.pos[2]), ship.angle);
    let mut n = 0;
    for (ui, u) in l.units.iter().enumerate() {
        for si in u.spawnpoint_indices() {
            let sp = &l.spawnpoints[si];
            let what = match (u.unit.room_type, sp.group()) {
                (RoomType::DeadEnd, 9) => {
                    n += 1;
                    format!("alcove {n}")
                }
                (RoomType::Room, 4) => format!("corner of unit {ui}"),
                _ => continue,
            };
            println!("  {what}: {:.0} {:.0}", px(sp.pos[0]), px(sp.pos[2]));
        }
    }
}

fn describe(l: &Layout) -> String {
    // Names for units: rooms r0.., alcoves a0.., hallways w.
    let mut name = vec![String::new(); l.units.len()];
    let (mut rooms, mut alcoves) = (0, 0);
    for (i, u) in l.units.iter().enumerate() {
        name[i] = match u.unit.room_type {
            RoomType::Room => {
                rooms += 1;
                format!("r{}", rooms - 1)
            }
            RoomType::DeadEnd => {
                alcoves += 1;
                format!("a{}", alcoves - 1)
            }
            RoomType::Hallway => "w".into(),
        };
    }
    let neighbor = |d: usize| l.doors[d].adjacent.map(|a| l.doors[a as usize].unit as usize);

    // Pod room doors.
    let pod_doors: Vec<String> = l.units[0]
        .door_indices()
        .map(|d| neighbor(d).map(|u| name[u].clone()).unwrap_or("?".into()))
        .collect();

    // Alcoves: what they hang off, contents, gate.
    let mut alc = Vec::new();
    for (i, u) in l.units.iter().enumerate() {
        if u.unit.room_type != RoomType::DeadEnd {
            continue;
        }
        let d = u.first_door as usize;
        let adj = l.doors[d].adjacent.unwrap() as usize;
        let parent = l.doors[adj].unit as usize;
        let parent_s = match l.units[parent].unit.room_type {
            RoomType::Room => format!("{}{}", name[parent], adj - l.units[parent].first_door as usize),
            _ => "w".into(),
        };
        let mut c = String::new();
        for si in u.spawnpoint_indices() {
            for so in &l.spawnpoints[si].contains {
                c.push(match so {
                    SpawnObject::Hole(_) => 'H',
                    SpawnObject::Item(it) if it.internal_name == "key" => 'K',
                    SpawnObject::Item(_) => 'M',
                    SpawnObject::CapTeki(..) => 'C',
                    _ => '?',
                });
            }
        }
        if c.is_empty() {
            c.push('-');
        }
        let gated = matches!(l.doors[d].seam, Some(SpawnObject::Gate(..)));
        alc.push(format!("{}{}:{}{}", name[i], parent_s, c, if gated { "g" } else { "" }));
    }

    let where_is = |pred: &dyn Fn(&SpawnObject) -> bool| -> String {
        for sp in &l.spawnpoints {
            if sp.contains.iter().any(|so| pred(so)) {
                return format!("{}/{}", name[sp.unit as usize], sp.group());
            }
        }
        "none".into()
    };
    let hole = where_is(&|so| matches!(so, SpawnObject::Hole(_)));
    let key = where_is(&|so| matches!(so, SpawnObject::Item(it) if it.internal_name == "key"));
    let medal = where_is(&|so| matches!(so, SpawnObject::Item(it) if it.internal_name != "key"));

    // Special teki: room, which of its two group 8 spots (0 near the middle, 1 by the corner spot) and C/B.
    let ship = l.spawnpoints[l.ship.unwrap() as usize].pos;
    let hole_pos = l.hole.map(|h| l.spawnpoints[h as usize].pos);
    let mut teki = Vec::new();
    let mut eligible = 0;
    let mut blocked = Vec::new();
    for (ui, u) in l.units.iter().enumerate() {
        if u.unit.room_type != RoomType::Room {
            continue;
        }
        for si in u.spawnpoint_indices() {
            let sp = &l.spawnpoints[si];
            if sp.group() != 8 {
                continue;
            }
            // Unrotated spot position tells which of the two it is.
            let which = if sp.spawnpoint.pos[0] > 0.0 { 1 } else { 0 };
            if ship.p2_dist(&sp.pos) >= 300.0 {
                eligible += 1;
                if let Some(h) = hole_pos {
                    if h.p2_dist(&sp.pos) < 150.0 {
                        blocked.push(format!("{}.{}", name[ui], which));
                    }
                }
            }
            for so in &sp.contains {
                if let SpawnObject::Teki(t, _) = so {
                    let c = if t.internal_name.contains("Pom") { 'C' } else { 'B' };
                    teki.push(format!("{}.{}{}", name[ui], which, c));
                }
            }
        }
    }

    // Closest any spot the hole could use comes to a special teki spot that's far enough from the pod.
    let ship_unit = l.spawnpoints[l.ship.unwrap() as usize].unit;
    let mut closest = f32::MAX;
    for a in &l.spawnpoints {
        let g = a.group();
        let hole_ok = (g == 4 && (a.unit != ship_unit || ship.p2_dist(&a.pos) >= 150.0)) || g == 9;
        if !hole_ok {
            continue;
        }
        for b in &l.spawnpoints {
            if b.group() == 8 && l.units[b.unit as usize].unit.room_type == RoomType::Room && ship.p2_dist(&b.pos) >= 300.0 {
                closest = closest.min(a.pos.p2_dist(&b.pos));
            }
        }
    }

    format!(
        "{:08X}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.0}",
        l.seed,
        pod_doors.join(","),
        alc.join(","),
        hole,
        key,
        medal,
        teki.join(","),
        eligible,
        if blocked.is_empty() { "-".into() } else { blocked.join(",") },
        closest
    )
}
