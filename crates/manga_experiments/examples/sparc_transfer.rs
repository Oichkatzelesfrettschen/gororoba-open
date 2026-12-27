// SPDX-License-Identifier: GPL-2.0-or-later
//! Test fixed halos on SPARC curves with and without luminous matter.

#[path = "physical_controls/sample.rs"]
pub mod sample;

use std::{collections::BTreeMap, env, fmt::Write, fs, path::PathBuf};

struct Ring {
    radius: f64,
    velocity: f64,
    error: f64,
    baryons: f64,
}

struct Galaxy<'a> {
    name: &'a str,
    distance: f64,
    rings: Vec<Ring>,
}

fn number(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "invalid SPARC number".into())
}

// A negative component marks an outward acceleration.
fn signed_square(v: f64) -> f64 {
    v * v.abs()
}

fn catalog<'a>(light: &'a str, curves: &str) -> Result<(Vec<Galaxy<'a>>, sample::Sample), String> {
    let mut galaxies = Vec::new();
    let mut indices = BTreeMap::new();
    // The shared selector expects numeric plate and target keys. Each ordinal
    // identifies one galaxy in this catalog only and never enters the split.
    let mut metadata = String::from("plateifu,mangaid,a,b,z,c,d,e,f,g,h,nsa_elpetro_mass\n");
    let mut velocities = String::from("name,r_kpc,v_obs_km_s,v_err_km_s\n");
    for line in light.lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.len() != 19
            || !row[0]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
        {
            return Err("invalid SPARC photometry".into());
        }
        let i = galaxies.len();
        let distance = number(row[2])?;
        let mass = 0.5e9 * number(row[7])?;
        if distance <= 0.0 || mass <= 0.0 || indices.insert(row[0], i).is_some() {
            return Err("invalid or duplicate SPARC galaxy".into());
        }
        galaxies.push(Galaxy {
            name: row[0],
            distance,
            rings: Vec::new(),
        });
        writeln!(metadata, "1-{i},1-{i},,,0,,,,,,,{}", mass.log10()).unwrap();
    }
    for line in curves.lines() {
        let row: Vec<_> = line.split_whitespace().collect();
        if row.len() != 10 {
            return Err("invalid SPARC curve".into());
        }
        let &i = indices.get(row[0]).ok_or("unknown SPARC galaxy")?;
        let galaxy = &mut galaxies[i];
        if number(row[1])? != galaxy.distance {
            return Err("inconsistent SPARC distance".into());
        }
        let radius = number(row[2])?;
        let velocity = number(row[3])?;
        let error = number(row[4])?;
        let baryons = signed_square(number(row[5])?)
            + 0.5 * signed_square(number(row[6])?)
            + 0.7 * signed_square(number(row[7])?);
        galaxy.rings.push(Ring {
            radius,
            velocity,
            error,
            baryons,
        });
        writeln!(velocities, "1-{i},{radius},{velocity},{error}").unwrap();
    }
    for g in &mut galaxies {
        if g.rings.is_empty() {
            return Err("missing SPARC curve".into());
        }
        g.rings.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    }
    Ok((galaxies, sample::select(&metadata, &velocities)?))
}

fn train(manga: &sample::Sample) -> [f64; 2] {
    let mut offsets = [0.0; 2];
    let mut count = 0;
    for (_, target) in manga.iter().filter(|(id, _)| !sample::held_out(id)) {
        let total = target.points.iter().map(|p| p.weight).sum::<f64>();
        for (k, offset) in offsets.iter_mut().enumerate() {
            *offset += target
                .points
                .iter()
                .map(|p| p.weight * p.residual[k])
                .sum::<f64>()
                / total;
        }
        count += 1;
    }
    assert!(count > 0);
    eprintln!("MaNGA training galaxies={count}");
    offsets.map(|v| v / f64::from(count))
}

fn with_baryons(halo: [f64; 2], baryons: f64) -> Option<[f64; 2]> {
    let squared = halo.map(|v| v * v + baryons);
    assert!(squared.iter().all(|v| v.is_finite()));
    squared
        .iter()
        .all(|v| *v > 0.0)
        .then(|| squared.map(f64::sqrt))
}

fn score(g: &Galaxy<'_>, target: &sample::Target, offsets: [f64; 2]) -> (usize, [f64; 8]) {
    assert_eq!(g.rings.len(), target.points.len());
    let mut sums = [0.0; 8];
    let mut total = 0.0;
    let mut count = 0;
    for (ring, point) in g.rings.iter().zip(&target.points) {
        assert_eq!((ring.radius, ring.error), (point.radius, point.sigma));
        let halo = point.residual.map(|v| ring.velocity - v);
        let Some(full) = with_baryons(halo, ring.baryons) else {
            continue;
        };
        for (k, value) in sums.iter_mut().enumerate() {
            let speed = if k % 4 < 2 { halo } else { full };
            let offset = if k < 4 { 0.0 } else { offsets[k % 2] };
            *value += point.weight * (ring.velocity - speed[k % 2] - offset).powi(2);
        }
        total += point.weight;
        count += 1;
    }
    if count > 0 {
        sums = sums.map(|v| (v / total).sqrt());
        assert!(sums.iter().all(|v| v.is_finite()));
    }
    (count, sums)
}

fn main() -> Result<(), String> {
    let root = env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("data/external"), PathBuf::from);
    let read = |path: &str| fs::read_to_string(root.join(path)).map_err(|e| format!("{path} {e}"));
    let offsets = train(&sample::select(
        &read("manga/dapall_selection.csv")?,
        &read("manga/rotcurves/manga_rotcurves_all.csv")?,
    )?);
    eprintln!("MaNGA offsets [NFW, DC14] km/s={offsets:?}");
    let light = read("sparc/table1.dat")?;
    let (galaxies, sample) = catalog(&light, &read("sparc/table2_rotcurves.dat")?)?;
    let mut kept = 0;
    let mut dropped = 0;
    println!(
        "name,radii,nfw,dc14,nfw_baryons,dc14_baryons,nfw_offset,dc14_offset,nfw_baryons_offset,dc14_baryons_offset"
    );
    for (i, g) in galaxies.iter().enumerate() {
        let Some(target) = sample.get(&format!("1-{i}")) else {
            continue;
        };
        let (count, errors) = score(g, target, offsets);
        dropped += g.rings.len() - count;
        if count < 8 {
            continue;
        }
        kept += 1;
        print!("{},{count}", g.name);
        for v in errors {
            print!(",{v:.12}");
        }
        println!();
    }
    eprintln!(
        "SPARC input={} eligible={} kept={kept} nonpositive squared speeds dropped={dropped}",
        galaxies.len(),
        sample.len()
    );
    if kept == 0 {
        return Err("empty common support".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_sign_and_common_support() {
        assert_eq!(
            with_baryons(
                [3.0, 3.0],
                0.5 * signed_square(4.0) + signed_square(2.0) + signed_square(2.0)
            ),
            Some([5.0, 5.0])
        );
        assert_eq!(
            with_baryons([5.0, 5.0], signed_square(-4.0)),
            Some([3.0, 3.0])
        );
        assert_eq!(with_baryons([5.0, 4.0], signed_square(-4.0)), None);
    }

    #[test]
    fn shared_selector_rejects_duplicate_radii() {
        let light = "A 10 1 0 2 65 5 2 0 1 7 0 66 0 1 0 0 2 Ref";
        let mut rows = String::new();
        for r in 1..=8 {
            writeln!(rows, "A 1 {r} 80 2 -1 4 10 0 0").unwrap();
        }
        let (galaxies, sample) = catalog(light, &rows).unwrap();
        assert_eq!(galaxies[0].rings[0].baryons, 77.0);
        let (count, errors) = score(&galaxies[0], &sample["1-0"], [0.0; 2]);
        assert_eq!(count, 8);
        assert_eq!(errors[..4], errors[4..]);
        rows.push_str("A 1 8 80 2 -1 4 10 0 0");
        assert!(matches!(catalog(light,&rows),Err(e) if e=="duplicate visit radius"));
    }
}
