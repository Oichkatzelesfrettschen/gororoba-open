// SPDX-License-Identifier: MIT
//! Direction 5: Cross-Dataset Cosmic Dendrogram
//!
//! Tests whether the combined 3D positions of objects from multiple
//! cosmological catalogs exhibit ultrametric (tree-like) structure
//! via hierarchical clustering and cophenetic correlation.
//!
//! # Method
//!
//! 1. Load FRBs (CHIME), GW events (GWTC-3)
//! 2. Assign 3D comoving positions where possible
//! 3. Build unified distance matrix (3D Euclidean in comoving Mpc)
//! 4. Single-linkage hierarchical clustering -> dendrogram
//! 5. Compute the cophenetic correlation and the ultrametric fraction
//! 6. Compare both with positions whose distances are permuted among the directions of the same catalog. Renaming the
//!    points, the null of cosmic_dendrogram, leaves both statistics as they are.
//!
//! # Usage
//!
//! cosmic-dendrogram-checked-inputs --frbs data/external/chime_frb_cat2.csv \
//!                   --gws data/external/GWTC-3_confident.csv \
//!                   --output data/csv/c071f_cosmic_dendrogram_checked_inputs.csv

use clap::Parser;
use std::path::PathBuf;

use cosmology_core::distances::{comoving_distance, planck2018, radec_to_cartesian};
use data_core::catalogs::{chime::parse_chime_csv_with_required_columns, gwtc::parse_gwtc3_csv};
use gororoba_cli_physics::frb_distances::{DmExcessColumn, load_frb_distances};
use rand::{RngExt, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use stats_core::ultrametric::dendrogram::{
    euclidean_distance_matrix_3d, hierarchical_ultrametric_test,
};
use std::collections::{HashMap, HashSet};

#[derive(Parser)]
#[command(name = "cosmic-dendrogram-checked-inputs")]
#[command(about = "Direction 5: Cross-dataset dendrogram ultrametricity test")]
struct Cli {
    /// Path to CHIME FRB CSV.
    #[arg(long, default_value = "data/external/chime_frb_cat2.csv")]
    frbs: PathBuf,

    /// Path to GWTC-3 confident events CSV.
    #[arg(long, default_value = "data/external/GWTC-3_confident.csv")]
    gws: PathBuf,

    /// Fixed observer-frame host DM to subtract (pc/cm^3), already redshift-diluted.
    #[arg(long, default_value = "50.0")]
    dm_host: f64,

    /// Galactic-model excess column used for the FRB distance conversion.
    #[arg(long, value_enum, default_value = "dm_exc_ne2001")]
    dm_column: DmExcessColumn,

    /// Maximum number of points for dendrogram (O(n^2) memory).
    #[arg(long, default_value = "5000")]
    max_points: usize,

    /// Keep every burst row. By default a source gives its first row, since the bursts of a repeater form groups.
    #[arg(long)]
    every_burst: bool,

    /// Number of permutations for null distribution.
    #[arg(long, default_value = "999")]
    n_permutations: usize,

    /// Output CSV path.
    #[arg(
        long,
        default_value = "data/csv/c071f_cosmic_dendrogram_checked_inputs.csv"
    )]
    output: PathBuf,
}

/// Direction on the sky and comoving distance of one object.
#[derive(Clone, Copy)]
struct Place {
    direction: [f64; 3],
    distance: f64,
}

/// The bytes of a name as a seed, so that an event keeps its direction under every toolchain.
fn seed_of(name: &str) -> anyhow::Result<[u8; 32]> {
    let mut seed = [0; 32];
    anyhow::ensure!(
        !name.is_empty() && name.len() <= 32,
        "an event name of 1 to 32 bytes: {name:?}"
    );
    seed[..name.len()].copy_from_slice(name.as_bytes());
    Ok(seed)
}

/// Uniform point on the celestial sphere in degrees: equal steps of the sine of the declination hold equal areas.
fn random_direction(rng: &mut ChaCha8Rng) -> (f64, f64) {
    let ra = rng.random_range(0.0..360.0);
    let sine: f64 = rng.random_range(-1.0..=1.0);
    (ra, sine.asin().to_degrees())
}

/// Draw at most max objects, each catalog by its share of the total and at least one of each.
fn sample_by_catalog(catalogs: &[Vec<Place>], max: usize, rng: &mut ChaCha8Rng) -> Vec<Vec<Place>> {
    let total: usize = catalogs.iter().map(Vec::len).sum();
    if total <= max {
        return catalogs.to_vec();
    }
    assert!(max >= catalogs.len(), "one place for each catalog");
    let mut quotas: Vec<usize> = catalogs
        .iter()
        .map(|c| (max * c.len() / total).max(usize::from(!c.is_empty())))
        .collect();
    // The places that the division leaves go to the largest remainders.
    let mut order: Vec<usize> = (0..catalogs.len())
        .filter(|&i| quotas[i] == max * catalogs[i].len() / total)
        .collect();
    order.sort_by_key(|&i| std::cmp::Reverse(max * catalogs[i].len() % total));
    let left = max.saturating_sub(quotas.iter().sum());
    for &i in order.iter().take(left) {
        quotas[i] += 1;
    }
    while quotas.iter().sum::<usize>() > max {
        *quotas.iter_mut().max().expect("a catalog") -= 1;
    }
    catalogs
        .iter()
        .zip(quotas)
        .map(|(catalog, quota)| {
            let mut drawn = catalog.clone();
            drawn.shuffle(rng);
            drawn.truncate(quota);
            drawn
        })
        .collect()
}

/// Cophenetic correlation of the single-linkage tree, and ultrametric fraction.
fn statistics(catalogs: &[Vec<Place>]) -> [f64; 2] {
    let points: Vec<(f64, f64, f64)> = catalogs
        .iter()
        .flatten()
        .map(|p| {
            let [x, y, z] = p.direction.map(|v| v * p.distance);
            (x, y, z)
        })
        .collect();
    let result =
        hierarchical_ultrametric_test(&euclidean_distance_matrix_3d(&points), points.len(), 0, 42);
    [result.cophenetic_correlation, result.ultrametric_fraction]
}

/// The distances of each catalog in random order among its directions.
fn permute_distances(catalogs: &[Vec<Place>], rng: &mut ChaCha8Rng) -> Vec<Vec<Place>> {
    catalogs
        .iter()
        .map(|catalog| {
            let mut distances: Vec<f64> = catalog.iter().map(|p| p.distance).collect();
            distances.shuffle(rng);
            let pairs = catalog.iter().zip(distances);
            pairs
                .map(|(p, distance)| Place { distance, ..*p })
                .collect()
        })
        .collect()
}

struct Comparison {
    value: f64,
    null_mean: f64,
    null_std: f64,
    p_value: f64,
}

fn compare(catalogs: &[Vec<Place>], n_permutations: usize, seed: u64) -> [Comparison; 2] {
    let observed = statistics(catalogs);
    let nulls: Vec<[f64; 2]> = (0..n_permutations as u64)
        .into_par_iter()
        .map(|k| {
            let mut rng = ChaCha8Rng::seed_from_u64(seed + 1 + k);
            statistics(&permute_distances(catalogs, &mut rng))
        })
        .collect();
    [0, 1].map(|s| {
        let value = observed[s];
        let count = n_permutations as f64;
        let null_mean = nulls.iter().map(|n| n[s]).sum::<f64>() / count;
        let variance = nulls
            .iter()
            .map(|n| (n[s] - null_mean).powi(2))
            .sum::<f64>()
            / count;
        let reached = nulls.iter().filter(|n| n[s] >= value).count();
        Comparison {
            value,
            null_mean,
            null_std: variance.sqrt(),
            p_value: (reached as f64 + 1.0) / (count + 1.0),
        }
    })
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    anyhow::ensure!(cli.n_permutations > 0, "at least one permutation");
    eprintln!("=== Direction 5: Cross-Dataset Cosmic Dendrogram ===");

    let sample = load_frb_distances(&cli.frbs, cli.dm_column, cli.dm_host)?;
    eprintln!(
        "DM column: {}; parsed positive-bonsai rows: {}; excluded excess: {}; excluded sky: {}; nonpositive cosmic DM: {}",
        cli.dm_column.header(),
        sample.parsed_rows,
        sample.invalid_excess,
        sample.invalid_sky_position,
        sample.nonpositive_cosmic_dm
    );
    let repeaters: HashMap<String, String> =
        parse_chime_csv_with_required_columns(&cli.frbs, &["tns_name", "repeater_name"])?
            .into_iter()
            .filter(|e| !matches!(e.repeater_name.trim(), "" | "-9999"))
            .map(|e| (e.tns_name, e.repeater_name))
            .collect();
    anyhow::ensure!(
        cli.every_burst || sample.distances.iter().all(|p| !p.name.trim().is_empty()),
        "a burst without a name"
    );
    let mut seen = HashSet::new();
    let mut redshifts = Vec::new();
    let mut frbs = Vec::new();
    let burst_rows = sample.distances.len();
    for point in sample.distances {
        let source = repeaters.get(&point.name).unwrap_or(&point.name).trim();
        if !cli.every_burst && !source.is_empty() && !seen.insert(source.to_owned()) {
            continue;
        }
        let (x, y, z) = point.cartesian_mpc;
        redshifts.push(point.redshift);
        frbs.push(Place {
            direction: [x, y, z].map(|v| v / point.comoving_mpc),
            distance: point.comoving_mpc,
        });
    }
    eprintln!("  FRBs: {} of {burst_rows} burst rows", frbs.len());

    // The table of confident events gives no sky position, so the name of an event seeds a random one.
    let gw_events = parse_gwtc3_csv(&cli.gws)?;
    let mut gws = Vec::new();
    for event in &gw_events {
        if !event.redshift.is_finite() || event.redshift <= 0.0 {
            continue;
        }
        let (ra, dec) = random_direction(&mut ChaCha8Rng::from_seed(seed_of(&event.common_name)?));
        let (x, y, z) = radec_to_cartesian(ra, dec, 1.0);
        redshifts.push(event.redshift);
        gws.push(Place {
            direction: [x, y, z],
            distance: comoving_distance(event.redshift, planck2018::OMEGA_M, planck2018::H0),
        });
    }
    eprintln!(
        "  GW events: {} (random sky positions); without a redshift: {}",
        gws.len(),
        gw_events.len() - gws.len()
    );
    anyhow::ensure!(
        frbs.len() + gws.len() >= 10,
        "too few objects for the analysis"
    );

    let catalogs = sample_by_catalog(
        &[frbs, gws],
        cli.max_points,
        &mut ChaCha8Rng::seed_from_u64(42),
    );
    let (n_frbs, n_gws) = (catalogs[0].len(), catalogs[1].len());
    eprintln!("Analyzing {n_frbs} FRBs and {n_gws} GW events");
    let results = compare(&catalogs, cli.n_permutations, 42);

    if let Some(parent) = cli.output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut wtr = csv::Writer::from_path(&cli.output)?;
    wtr.write_record(["metric", "value", "null_mean", "null_std", "p_value"])?;
    for (name, c) in ["cophenetic_correlation", "ultrametric_fraction"]
        .iter()
        .zip(&results)
    {
        eprintln!(
            "{name}: {:.4} (null {:.4} +/- {:.4}), p = {:.4}",
            c.value, c.null_mean, c.null_std, c.p_value
        );
        let [value, mean, std, p] =
            [c.value, c.null_mean, c.null_std, c.p_value].map(|v| format!("{v:.6}"));
        wtr.write_record([name, value.as_str(), &mean, &std, &p])?;
    }
    for (name, count) in [("n_frbs", n_frbs), ("n_gw_events", n_gws)] {
        wtr.write_record([name, &count.to_string(), "N/A", "N/A", "N/A"])?;
    }
    wtr.flush()?;
    let (low, high) = redshifts
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &z| {
            (lo.min(z), hi.max(z))
        });
    eprintln!("Redshift range before the sample: [{low:.4}, {high:.4}]");
    eprintln!("Results written to {}", cli.output.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(n: usize, seed: u64, distance: impl Fn(usize, &mut ChaCha8Rng) -> f64) -> Vec<Place> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        (0..n)
            .map(|i| {
                let (ra, dec) = random_direction(&mut rng);
                let (x, y, z) = radec_to_cartesian(ra, dec, 1.0);
                Place {
                    direction: [x, y, z],
                    distance: distance(i, &mut rng),
                }
            })
            .collect()
    }

    #[test]
    fn a_small_catalog_keeps_its_share_of_the_sample() {
        let catalogs = [places(3000, 1, |_, _| 1.0), places(35, 2, |_, _| 2.0)];
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        let counts = |max, rng: &mut _| {
            let drawn = sample_by_catalog(&catalogs, max, rng);
            (drawn[0].len(), drawn[1].len())
        };
        assert_eq!(counts(300, &mut rng), (297, 3));
        assert_eq!(counts(20, &mut rng), (19, 1));
        assert_eq!(counts(5000, &mut rng), (3000, 35));
        // A catalog raised to one place takes no second one from its remainder.
        let sizes = |lengths: &[usize], max| {
            let catalogs: Vec<_> = lengths.iter().map(|&n| places(n, 5, |_, _| 1.0)).collect();
            let drawn = sample_by_catalog(&catalogs, max, &mut ChaCha8Rng::seed_from_u64(6));
            drawn.iter().map(Vec::len).collect::<Vec<_>>()
        };
        assert_eq!(sizes(&[100, 100, 2, 2], 101), [50, 49, 1, 1]);
        assert_eq!(sizes(&[33, 27, 18], 4), [2, 1, 1]);
    }

    #[test]
    fn a_name_is_a_seed() {
        assert_eq!(seed_of("GW150914").unwrap()[..9], *b"GW150914\0");
        assert!(seed_of("").is_err() && seed_of(&"x".repeat(33)).is_err());
    }

    #[test]
    fn directions_fill_the_sphere_evenly() {
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        let polar = (0..20_000)
            .filter(|_| random_direction(&mut rng).1.abs() > 60.0)
            .count() as f64;
        // The caps above 60 degrees hold 1 - sin 60 = 0.134 of the sphere; a uniform declination gives 0.333.
        assert!((polar / 20_000.0 - 0.134).abs() < 0.01, "{polar}");
    }

    #[test]
    fn the_null_holds_without_groups_and_sees_groups() {
        let p = |seed: u64, groups: bool| {
            let mut places = places(120, seed, |_, rng| rng.random_range(0.5..1.5));
            if groups {
                for i in 0..120 {
                    let center = places[i % 6];
                    places[i] = Place {
                        direction: center.direction,
                        distance: center.distance + 0.002 * i as f64 / 6.0,
                    };
                }
            }
            compare(&[places], 39, 1000 * seed).map(|c| usize::from(c.p_value <= 0.05))
        };
        let count = |groups| {
            (0..40).fold([0, 0], |n, seed| {
                let hit = p(seed, groups);
                [n[0] + hit[0], n[1] + hit[1]]
            })
        };
        let (without, with) = (count(false), count(true));
        println!("rejected of 40: {without:?} without groups, {with:?} with six groups");
        assert!(without.iter().all(|&n| n <= 7));
        assert!(with[1] >= 30);
    }
}
