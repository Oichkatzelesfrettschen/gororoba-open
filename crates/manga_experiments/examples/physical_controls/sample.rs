// SPDX-License-Identifier: GPL-2.0-or-later
//! The two profiles share one sorted measurement table and one mass definition.

use cosmology_core::nfw_utils::{
    dc14_enclosed_mass, dc14_shape_params, nfw_enclosed_mass_from_params, nfw_params_from_mass,
};
use manga_experiments::common::{G_KPC_KMS2, predicted_wavenumbers_cd16};
use std::collections::BTreeMap;

pub const MODES: usize = 7;
pub struct Point {
    pub radius: f64,
    pub sigma: f64,
    pub weight: f64,
    pub residual: [f64; 2],
    pub basis: [(f64, f64); MODES],
}

pub struct Target {
    pub plate: String,
    pub points: Vec<Point>,
}

pub type Sample = BTreeMap<String, Target>;

pub fn held_out(id: &str) -> bool {
    let hash = id.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    hash.is_multiple_of(5)
}

// The Moster et al. (2013) z=0 inversion uses the survey's 0.01 dex grid.
fn halo_mass(stellar: f64) -> f64 {
    let goal = 10_f64.powf(stellar);
    let mut best = (f64::INFINITY, 0.0);
    for i in 0..500 {
        let log_mass = 10.0 + 0.01 * f64::from(i);
        let mass = 10_f64.powf(log_mass);
        let ratio = mass / 10_f64.powf(11.59);
        let error = (0.0702 * mass / (ratio.powf(-1.376) + ratio.powf(0.608)) - goal).abs();
        if error < best.0 {
            best = (error, log_mass);
        }
    }
    best.1
}

fn mass_profiles(mass: f64, z: f64, x: f64) -> (f64, impl Fn(f64) -> [f64; 2]) {
    let p = nfw_params_from_mass(mass, z);
    let dc = dc14_shape_params(x);
    let rs = p.r_s_kpc;
    // Set the logarithmic slope to -2 at the NFW scale radius.
    let scale = p.r_s_kpc * ((dc.beta - 2.0) / (2.0 - dc.gamma)).powf(1.0 / dc.alpha);
    let density = mass / dc14_enclosed_mass(p.r200_kpc, scale, 1.0, &dc);
    let radius = p.r200_kpc;
    let enclosed = move |r| {
        [
            nfw_enclosed_mass_from_params(r, &p),
            dc14_enclosed_mass(r, scale, density, &dc),
        ]
    };
    for value in enclosed(radius) {
        assert!((value / mass - 1.0).abs() < 1e-8, "inconsistent M200");
    }
    (rs, enclosed)
}

fn key(value: &str) -> Result<&str, String> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    match value.split_once('-') {
        Some((a, b)) if digits(a) && digits(b) => Ok(value),
        _ => Err("invalid survey identifier".into()),
    }
}

fn number(value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| "invalid survey number".into())
}

pub fn select(metadata: &str, curves: &str) -> Result<Sample, String> {
    let mut entries = BTreeMap::new();
    let mut rows = metadata.lines();
    let header: Vec<_> = rows.next().unwrap_or_default().split(',').collect();
    if header.first() != Some(&"plateifu")
        || header.get(1) != Some(&"mangaid")
        || header.get(4) != Some(&"z")
        || header.get(11) != Some(&"nsa_elpetro_mass")
    {
        return Err("unexpected selection header".into());
    }
    for line in rows {
        let row: Vec<_> = line.split(',').collect();
        if row.len() != header.len() {
            return Err("invalid selection row".into());
        }
        // The catalog includes plates without curves and missing stellar masses.
        // Validate each physical field when a curve references its plate.
        let meta = (key(row[1])?, row[4], row[11]);
        if entries.insert(key(row[0])?, meta).is_some() {
            return Err("duplicate plate-IFU in selection".into());
        }
    }

    let mut visits = BTreeMap::new();
    let mut lines = curves.lines();
    let expected = "name,r_kpc,v_obs_km_s,v_err_km_s";
    if lines.next() != Some(expected) {
        return Err("unexpected velocity header".into());
    }
    for line in lines.filter(|line| *line != expected) {
        let row: Vec<_> = line.split(',').collect();
        if row.len() != 4 {
            return Err("invalid velocity row".into());
        }
        let (r, v, sigma) = (number(row[1])?, number(row[2])?, number(row[3])?);
        if r <= 0.0 || sigma <= 0.0 {
            return Err("nonpositive radius or uncertainty".into());
        }
        visits
            .entry(key(row[0])?)
            .or_insert_with(Vec::new)
            .push((r, v, sigma));
    }

    let mut targets = Sample::new();
    let modes = predicted_wavenumbers_cd16();
    for (plate, mut rows) in visits {
        let &(id, z, stellar) = entries.get(plate).ok_or("unmatched plate-IFU")?;
        let (z, stellar) = (number(z)?, number(stellar)?);
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        if rows.windows(2).any(|p| p[0].0 == p[1].0) {
            return Err("duplicate visit radius".into());
        }
        if targets.contains_key(id) || stellar < 7.0 || z < 0.0 || rows.len() < 8 {
            continue;
        }
        let log_mass = halo_mass(stellar);
        let x = stellar - log_mass;
        if !(-4.1..=-1.3).contains(&x) {
            continue;
        }
        let (rs, enclosed) = mass_profiles(10_f64.powf(log_mass), z, x);
        let mut points = Vec::new();
        for (radius, v, sigma) in rows {
            let residual = enclosed(radius).map(|mass| v - (G_KPC_KMS2 * mass / radius).sqrt());
            let weight = 1.0 / (sigma * sigma);
            if !residual.iter().all(|v| v.is_finite()) || !weight.is_finite() || weight <= 0.0 {
                return Err("invalid model or velocity weight".into());
            }
            points.push(Point {
                radius,
                sigma,
                weight,
                residual,
                basis: std::array::from_fn(|j| (modes[j] * radius / rs).sin_cos()),
            });
        }
        targets.insert(
            id.to_owned(),
            Target {
                plate: plate.to_owned(),
                points,
            },
        );
    }
    if targets.is_empty() {
        return Err("no eligible targets".into());
    }
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matched_halos_share_m200_and_grow_with_radius() {
        let mass = 1e12;
        let r200 = nfw_params_from_mass(mass, 0.03).r200_kpc;
        for x in [-4.1, -2.33, -1.3] {
            let (rs, enclosed) = mass_profiles(mass, 0.03, x);
            for (inner, outer) in enclosed(rs).into_iter().zip(enclosed(r200)) {
                assert!(inner > 0.0 && inner < outer);
                assert!((outer / mass - 1.0).abs() < 1e-8);
            }
        }
        assert!((dc14_shape_params(-2.33).alpha - (2.94 - 2_f64.log10())).abs() < 1e-12);
    }

    #[test]
    fn only_referenced_plates_require_finite_mass() {
        let metadata = "plateifu,mangaid,a,b,z,c,d,e,f,g,h,nsa_elpetro_mass\n1-1,5-6,0,0,0.01,0,0,0,0,0,0,10\n2-1,5-7,0,0,0.01,0,0,0,0,0,0,nan";
        let mut csv = String::from("name,r_kpc,v_obs_km_s,v_err_km_s\n");
        for i in 1..=8 {
            csv.push_str(&format!("1-1,{i},90,2\n"));
        }
        assert_eq!(select(metadata, &csv).unwrap().len(), 1);
        csv.push_str("2-1,1,90,2\n");
        assert!(matches!(select(metadata, &csv), Err(error) if error == "invalid survey number"));
    }

    #[test]
    fn one_eligible_visit_per_id_and_identical_sorted_support() {
        let metadata = "plateifu,mangaid,a,b,z,c,d,e,f,g,h,nsa_elpetro_mass\n2-1,5-6,0,0,0.01,0,0,0,0,0,0,10\n1-1,5-6,0,0,0.01,0,0,0,0,0,0,10";
        let mut csv = String::from("name,r_kpc,v_obs_km_s,v_err_km_s\n");
        for i in (1..=8).rev() {
            csv.push_str(&format!("2-1,{i},80,4\n1-1,{i},90,2\n"));
        }
        let sample = select(metadata, &csv).unwrap();
        assert_eq!(sample.len(), 1);
        let target = &sample["5-6"];
        assert_eq!(target.plate, "1-1");
        assert_eq!(target.points[0].radius, 1.0);
        assert_eq!(target.points[0].weight, 0.25);
        assert!(select(metadata, &csv.replace(",90,2", ",90,0")).is_err());
        assert!(select(metadata, &(csv + "1-1,7,100,1\n")).is_err());
    }
}
