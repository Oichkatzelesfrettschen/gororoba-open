//! Cross-Dataset Ultrametric Analysis
//!
//! Runs Direction 2 (multi-attribute Euclidean ultrametricity) on every
//! available astrophysical catalog:
//!
//! - CHIME/FRB Cat 2: (log_DM, gl, gb)
//! - ATNF Pulsars: (log_DM, gl, gb)
//! - GWOSC GW Events: (log_chirp_mass, z, q, chi_eff) -- 219 events O1-O4a
//! - Pantheon+ SN Ia: (z, mu, x1, c)
//! - Gaia DR3 Nearby Stars: (parallax, pmra, pmdec, rv, G_mag, bp_rp)
//! - SDSS DR18 Quasars: (z, u, g, r, i)
//! - Fermi GBM GRBs: (log_t90, log_fluence, ra, dec) -- 4203 GRBs
//!
//! For each dataset, normalizes attributes to `[0,1]`, computes Euclidean
//! distance matrices, and runs the ultrametric fraction test against a
//! column-shuffled null. Reports p-values per dataset with CSV output.
//!
//! Usage:
//!   multi-dataset-ultrametric                     # Use default data paths
//!   multi-dataset-ultrametric --data-dir /path    # Custom data directory
//!   multi-dataset-ultrametric --json              # JSON output

use chrono::Datelike;
use clap::Parser;
use data_core::{
    CatalogFeatureCube, complete_rows, filter_count, parse::parse_release_time,
    parse_catalog_feature_cube_json,
};
use rand::{SeedableRng, prelude::*};
use rayon::prelude::*;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use stats_core::ultrametric::{
    baire::{
        AttributeSpec, BaireEncoder, BaireTestResult, euclidean_distance_matrix,
        euclidean_ultrametric_test, matrix_free_tolerance_curve, matrix_free_ultrametric_test,
        normalize_data_column_major,
    },
    benjamini_hochberg,
    copula::{CopulaNull, NullComparison, compare_with_null, reference_bandwidth},
    dendrogram::multi_linkage_test,
};
// GPU types are only available when the `gpu` feature (and therefore stats_core/gpu) is compiled in.
#[cfg(feature = "gpu")]
use stats_core::ultrametric::gpu::{GpuUltrametricEngine, to_f32_column_major};

// Stub type used when the `gpu` feature is absent.
// Every call to `try_new()` and `to_f32_column_major` is inside a
// `#[cfg(feature = "gpu")]`-guarded block and is therefore never compiled
// without the feature; only the struct's name is needed here (for type
// annotations such as `Option<Arc<GpuUltrametricEngine>>`).
#[cfg(not(feature = "gpu"))]
struct GpuUltrametricEngine;

#[derive(Parser)]
#[command(name = "multi-dataset-ultrametric")]
#[command(about = "Cross-dataset ultrametric analysis on all available catalogs")]
struct Args {
    /// Data directory for downloaded files.
    #[arg(long, default_value = "data/external")]
    data_dir: String,

    /// Number of triples for ultrametric fraction test.
    /// GPU default: 10_000_000, CPU default: 100_000.
    #[arg(long)]
    n_triples: Option<usize>,

    /// Number of permutations for null distribution.
    #[arg(long, default_value = "200")]
    n_permutations: usize,

    /// Output CSV path.
    #[arg(long, default_value = "data/csv/c071g_multi_dataset_ultrametric.csv")]
    output: PathBuf,

    /// Output as JSON.
    #[arg(long)]
    json: bool,

    /// Optional generic catalog feature cube JSON. When provided, its
    /// per-dataset matrices are analyzed in addition to the direct loaders.
    #[arg(long)]
    catalog_cube_json: Option<PathBuf>,

    /// Feature mode to use for the optional generic catalog cube.
    #[arg(long, default_value = "raw")]
    catalog_feature_mode: String,

    /// Analyze only datasets sourced from the optional catalog cube.
    #[arg(long)]
    catalog_cube_only: bool,

    /// Restrict the run to dataset names matching any provided filter.
    #[arg(long)]
    dataset_filter: Vec<String>,

    /// Enable exploration mode: sweep attribute subsets, multiple metrics,
    /// tolerance curves, and multi-linkage dendrogram tests. Reports
    /// BH-FDR adjusted p-values.
    #[arg(long)]
    explore: bool,

    /// Test each distinct row of a dataset once: two equal rows make every triple isosceles, and the shuffle breaks
    /// the repeats.
    #[arg(long, conflicts_with = "explore")]
    distinct_rows: bool,

    /// Compare every attribute subset with three nulls on the CPU: shuffled columns, a Gaussian copula, and the normal
    /// scores of the data blurred at a quarter of the reference bandwidth. The last one keeps structure wider
    /// than the blur: narrow groups and thin curves exceed it, and a hierarchy of overlapping groups seldom does.
    #[arg(long, conflicts_with_all = ["explore", "json", "distinct_rows", "catalog_cube_json"])]
    dependence_nulls: bool,

    /// Disable GPU acceleration (force CPU-only mode).
    #[arg(long)]
    no_gpu: bool,
}

/// Loader function type: returns (data rows, attribute specs) or None.
type LoaderFn = Box<dyn Fn(&Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)>>;
type CatalogCubeDataset = (String, Vec<Vec<f64>>, Vec<AttributeSpec>);

#[derive(Debug, Clone, Copy)]
enum CatalogCubeFeatureMode {
    Raw,
    Residualized,
}

impl CatalogCubeFeatureMode {
    fn parse(value: &str) -> anyhow::Result<Self> {
        match value {
            "raw" => Ok(Self::Raw),
            "residualized" => Ok(Self::Residualized),
            other => anyhow::bail!(
                "unsupported catalog feature mode '{other}'; expected raw or residualized"
            ),
        }
    }
}

fn dataset_selected(name: &str, filters: &[String]) -> bool {
    if filters.is_empty() {
        return true;
    }
    let normalized_name = normalize_dataset_label(name);
    filters.iter().any(|filter| {
        let normalized_filter = normalize_dataset_label(filter);
        normalized_name.contains(&normalized_filter) || normalized_filter.contains(&normalized_name)
    })
}

fn normalize_dataset_label(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '_', '/'], "-")
}

/// Result row for one dataset analysis.
struct DatasetResult {
    name: String,
    n_objects: usize,
    attributes: String,
    um_fraction: f64,
    null_mean: f64,
    null_std: f64,
    p_value: f64,
    verdict: String,
}

/// One row from exploration mode: a single (dataset, subset, metric) test.
struct ExploreRow {
    dataset: String,
    subset: String,
    metric: String,
    n_objects: usize,
    value: f64,
    null_mean: f64,
    effect_size: f64,
    raw_p: f64,
    adj_p: f64,
    significant: bool,
}

/// Generate all subsets of indices of size `min_size..=total`.
fn attribute_subsets(total: usize, min_size: usize) -> Vec<Vec<usize>> {
    let mut result = Vec::new();
    for size in min_size..=total {
        let mut combo = vec![0usize; size];
        generate_combinations(total, size, 0, 0, &mut combo, &mut result);
    }
    result
}

fn generate_combinations(
    n: usize,
    k: usize,
    start: usize,
    depth: usize,
    current: &mut Vec<usize>,
    result: &mut Vec<Vec<usize>>,
) {
    if depth == k {
        result.push(current.clone());
        return;
    }
    for i in start..n {
        current[depth] = i;
        generate_combinations(n, k, i + 1, depth + 1, current, result);
    }
}

/// Project data to a subset of columns.
fn project_data(
    data: &[Vec<f64>],
    specs: &[AttributeSpec],
    indices: &[usize],
) -> (Vec<Vec<f64>>, Vec<AttributeSpec>) {
    let projected: Vec<Vec<f64>> = data
        .iter()
        .map(|row| indices.iter().map(|&i| row[i]).collect())
        .collect();
    let proj_specs: Vec<AttributeSpec> = indices
        .iter()
        .enumerate()
        .map(|(new_col, &old_col)| {
            attr(
                &specs[old_col].name,
                &projected,
                new_col,
                specs[old_col].log_scale,
            )
        })
        .collect();
    (projected, proj_specs)
}

/// Run the full exploration battery on a single dataset.
///
/// When a GPU engine is provided, uses CUDA for massively parallel triple
/// evaluation (10M+ triples per kernel launch, all 20 epsilon thresholds
/// simultaneously). Falls back to CPU matrix-free approach otherwise.
///
/// Subsets are parallelized across CPU cores with rayon. When using GPU,
/// the GPU is shared across subsets (one kernel launch at a time, but
/// subsets are processed in parallel on CPU for data prep).
fn explore_dataset(
    name: &str,
    data: &[Vec<f64>],
    specs: &[AttributeSpec],
    n_triples: usize,
    n_perms: usize,
    gpu: Option<&Arc<GpuUltrametricEngine>>,
) -> Vec<ExploreRow> {
    let actual_n = data.len();

    // Generate attribute subsets (min size 2)
    let subsets = attribute_subsets(specs.len(), 2);

    // GPU path: available only when the `gpu` feature is compiled in.
    // Early-return here when a GPU engine is present; fall through to the CPU
    // path when gpu=None or when the feature is absent.
    #[cfg(feature = "gpu")]
    if let Some(gpu_engine) = gpu {
        // Sequential subset processing: GPU is the bottleneck, not CPU.
        // Each subset gets the full device for its kernel launches.
        let gpu_engine = Arc::clone(gpu_engine);
        return subsets
            .iter()
            .enumerate()
            .flat_map(|(subset_idx, subset_indices)| {
                let (proj_data, proj_specs) = project_data(data, specs, subset_indices);
                let subset_name: String = proj_specs
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join("+");

                let encoder = BaireEncoder::new(proj_specs.clone(), 10, 4);
                let base_seed = 12345_u64 + (subset_idx as u64) * 10_000;

                // Normalize and convert to f32 for GPU
                let (cols_f64, n, d) = normalize_data_column_major(&encoder, &proj_data);
                let mut cols_f32 = to_f32_column_major(&cols_f64);

                let mut subset_rows = Vec::new();

                // GPU: single call computes fraction + tolerance curve together
                match gpu_engine.ultrametric_test(
                    &mut cols_f32,
                    n,
                    d,
                    n_triples,
                    n_perms,
                    base_seed,
                ) {
                    Ok(result) => {
                        // 1. Main fraction test
                        subset_rows.push(ExploreRow {
                            dataset: name.to_string(),
                            subset: subset_name.clone(),
                            metric: "um_fraction_eps05".to_string(),
                            n_objects: actual_n,
                            value: result.ultrametric_fraction,
                            null_mean: result.null_fraction_mean,
                            effect_size: result.ultrametric_fraction - result.null_fraction_mean,
                            raw_p: result.p_value,
                            adj_p: f64::NAN,
                            significant: false,
                        });

                        // 2. Tolerance curve AUC
                        let auc_p = if result.tolerance_curve.auc_excess > 0.0 {
                            result.p_value
                        } else {
                            1.0
                        };
                        subset_rows.push(ExploreRow {
                            dataset: name.to_string(),
                            subset: subset_name.clone(),
                            metric: "tolerance_auc".to_string(),
                            n_objects: actual_n,
                            value: result.tolerance_curve.auc_excess,
                            null_mean: 0.0,
                            effect_size: result.tolerance_curve.auc_excess,
                            raw_p: auc_p,
                            adj_p: f64::NAN,
                            significant: false,
                        });
                    }
                    Err(e) => {
                        eprintln!("      GPU error on {}/{}: {}", name, subset_name, e);
                    }
                }

                // 3. Multi-linkage dendrogram (CPU-only, requires O(N^2))
                if actual_n <= 500 {
                    let dist_matrix = euclidean_distance_matrix(&encoder, &proj_data);
                    let ml = multi_linkage_test(
                        &dist_matrix,
                        proj_data.len(),
                        n_perms.min(50),
                        base_seed + 2_000_000,
                    );
                    for dr in &ml.results {
                        subset_rows.push(ExploreRow {
                            dataset: name.to_string(),
                            subset: subset_name.clone(),
                            metric: format!("coph_corr_{}", dr.linkage_method),
                            n_objects: actual_n,
                            value: dr.cophenetic_correlation,
                            null_mean: dr.null_cophenetic_mean,
                            effect_size: dr.cophenetic_correlation - dr.null_cophenetic_mean,
                            raw_p: dr.p_value,
                            adj_p: f64::NAN,
                            significant: false,
                        });
                    }
                }

                subset_rows
            })
            .collect();
    }

    // Suppress the parameter lint when the `gpu` feature is compiled out
    // (the parameter is structurally required for the feature-enabled path).
    #[cfg(not(feature = "gpu"))]
    let _ = gpu;

    {
        // CPU path: parallel subset processing with rayon
        subsets
            .par_iter()
            .enumerate()
            .flat_map(|(subset_idx, subset_indices)| {
                let (proj_data, proj_specs) = project_data(data, specs, subset_indices);
                let subset_name: String = proj_specs
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join("+");

                let encoder = BaireEncoder::new(proj_specs.clone(), 10, 4);
                let mut subset_rows = Vec::new();
                let base_seed = 12345_u64 + (subset_idx as u64) * 10_000;

                // 1. Matrix-free fraction test
                let baire_result: BaireTestResult = matrix_free_ultrametric_test(
                    &encoder,
                    &proj_data,
                    n_triples,
                    n_perms.min(200),
                    base_seed,
                );
                subset_rows.push(ExploreRow {
                    dataset: name.to_string(),
                    subset: subset_name.clone(),
                    metric: "um_fraction_eps05".to_string(),
                    n_objects: actual_n,
                    value: baire_result.ultrametric_fraction,
                    null_mean: baire_result.null_fraction_mean,
                    effect_size: baire_result.ultrametric_fraction
                        - baire_result.null_fraction_mean,
                    raw_p: baire_result.p_value,
                    adj_p: f64::NAN,
                    significant: false,
                });

                // 2. Matrix-free tolerance curve
                let tc = matrix_free_tolerance_curve(
                    &encoder, &proj_data, n_triples, n_perms, base_seed,
                );
                let auc_p = if tc.auc_excess > 0.0 {
                    baire_result.p_value
                } else {
                    1.0
                };
                subset_rows.push(ExploreRow {
                    dataset: name.to_string(),
                    subset: subset_name.clone(),
                    metric: "tolerance_auc".to_string(),
                    n_objects: actual_n,
                    value: tc.auc_excess,
                    null_mean: 0.0,
                    effect_size: tc.auc_excess,
                    raw_p: auc_p,
                    adj_p: f64::NAN,
                    significant: false,
                });

                // 3. Multi-linkage dendrogram (requires O(N^2); only for N<=500)
                if actual_n <= 500 {
                    let dist_matrix = euclidean_distance_matrix(&encoder, &proj_data);
                    let n = proj_data.len();
                    let ml =
                        multi_linkage_test(&dist_matrix, n, n_perms.min(50), base_seed + 2_000_000);
                    for dr in &ml.results {
                        subset_rows.push(ExploreRow {
                            dataset: name.to_string(),
                            subset: subset_name.clone(),
                            metric: format!("coph_corr_{}", dr.linkage_method),
                            n_objects: actual_n,
                            value: dr.cophenetic_correlation,
                            null_mean: dr.null_cophenetic_mean,
                            effect_size: dr.cophenetic_correlation - dr.null_cophenetic_mean,
                            raw_p: dr.p_value,
                            adj_p: f64::NAN,
                            significant: false,
                        });
                    }
                }

                subset_rows
            })
            .collect()
    }
}

/// Drops each row with a value that is not finite, and says how many records of a table lack an attribute or lie
/// outside the range its loader accepts.
fn keep_complete_rows(name: &str, total: usize, rows: &mut Vec<Vec<f64>>) {
    rows.retain(|row| row.iter().all(|value| value.is_finite()));
    if rows.len() < total {
        eprintln!(
            "  {name} -- {} of {total} records are left out",
            total - rows.len()
        );
    }
}

fn load_chime_frb(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("chime_frb_cat2.csv");
    if !path.exists() {
        return None;
    }
    let events = data_core::catalogs::chime::parse_chime_csv_with_required_columns(
        &path,
        &["tns_name", "repeater_name"],
    )
    .expect("a burst table with the names of its sources");
    // The bursts of a repeater share its position and nearly its dispersion measure, and the sub-bursts of an event share
    // both, so each source gives its first complete row. Repeated rows alone raise the fraction above that of shuffled
    // columns.
    assert!(
        events.iter().all(|e| !e.tns_name.trim().is_empty()),
        "a burst without a name"
    );
    let mut seen = std::collections::HashSet::new();
    let mut rows = Vec::new();
    for e in &events {
        if ![e.bonsai_dm, e.gl, e.gb].iter().all(|v| v.is_finite()) {
            continue;
        }
        if e.bonsai_dm <= 0.0 {
            continue;
        }
        let source = match e.repeater_name.trim() {
            "" | "-9999" => e.tns_name.trim(),
            repeater => repeater,
        };
        if !source.is_empty() && !seen.insert(source) {
            continue;
        }
        rows.push(vec![e.bonsai_dm.log10(), e.gl, e.gb]);
    }
    keep_complete_rows("CHIME/FRB Cat 2", events.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_DM", &rows, 0, false),
        attr("gl", &rows, 1, false),
        attr("gb", &rows, 2, false),
    ];
    Some((rows, specs))
}

fn load_atnf_pulsars(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("atnf_pulsars.csv");
    if !path.exists() {
        return None;
    }
    let pulsars = data_core::catalogs::atnf::parse_atnf_csv(&path).ok()?;
    let mut rows = Vec::new();
    for pulsar in &pulsars {
        if pulsar.dm.is_finite()
            && pulsar.gl.is_finite()
            && pulsar.gb.is_finite()
            && pulsar.dm > 0.0
        {
            rows.push(vec![pulsar.dm.log10(), pulsar.gl, pulsar.gb]);
        }
    }
    keep_complete_rows("ATNF Pulsars", pulsars.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_DM", &rows, 0, false),
        attr("gl", &rows, 1, false),
        attr("gb", &rows, 2, false),
    ];
    Some((rows, specs))
}

fn load_gwtc3(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    // Try the full GWOSC catalog first, fall back to GWTC-3 confident
    let gwosc_path = dir.join("gwosc_all_events.csv");
    let gwtc3_path = dir.join("GWTC-3_confident.csv");

    if gwosc_path.exists() {
        // Parse the full GWOSC catalog (CSV with standard column names)
        return load_gwosc_csv(&gwosc_path);
    }
    if !gwtc3_path.exists() {
        return None;
    }
    let events = data_core::catalogs::gwtc::parse_gwtc3_csv(&gwtc3_path).ok()?;
    let mut rows = Vec::new();
    for e in &events {
        if [
            e.chirp_mass_source,
            e.mass_1_source,
            e.mass_2_source,
            e.redshift,
        ]
        .iter()
        .any(|value| value.is_nan() || *value <= 0.0)
        {
            continue;
        }
        let q = e.mass_2_source / e.mass_1_source;
        rows.push(vec![e.chirp_mass_source.log10(), e.redshift, q]);
    }
    keep_complete_rows("GWTC-3", events.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_chirp_mass", &rows, 0, false),
        attr("z", &rows, 1, false),
        attr("q", &rows, 2, false),
    ];
    Some((rows, specs))
}

/// Load the combined GWTC catalog from GWOSC (219 unique events, O1 through O4a).
fn load_gwosc_csv(path: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let content = std::fs::read_to_string(path).ok()?;
    let mut rows = Vec::new();
    let mut header_seen = false;
    let mut idx_m1 = None;
    let mut idx_m2 = None;
    let mut idx_mc = None;
    let mut idx_z = None;
    let mut idx_chi = None;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !header_seen {
            let cols: Vec<&str> = trimmed.split(',').collect();
            for (i, c) in cols.iter().enumerate() {
                let lc = c.trim().to_lowercase();
                match lc.as_str() {
                    "mass_1_source" => idx_m1 = Some(i),
                    "mass_2_source" => idx_m2 = Some(i),
                    "chirp_mass_source" => idx_mc = Some(i),
                    "redshift" => idx_z = Some(i),
                    "chi_eff" => idx_chi = Some(i),
                    _ => {}
                }
            }
            header_seen = true;
            continue;
        }
        let fields: Vec<&str> = trimmed.split(',').collect();
        let parse = |idx: Option<usize>| -> Option<f64> {
            idx.and_then(|i| fields.get(i)).and_then(|s| {
                let s = s.trim();
                s.parse().ok().filter(|value: &f64| value.is_finite())
            })
        };
        let mc = parse(idx_mc);
        let z = parse(idx_z);
        let m1 = parse(idx_m1);
        let m2 = parse(idx_m2);
        let chi = parse(idx_chi);

        if let (Some(mc), Some(z), Some(m1), Some(m2), Some(chi)) = (mc, z, m1, m2, chi)
            && mc > 0.0
            && m1 > 0.0
        {
            let q = m2 / m1;
            rows.push(vec![mc.log10(), z, q, chi]);
        }
    }
    keep_complete_rows(
        "GWOSC GW Events",
        content.lines().skip(1).count(),
        &mut rows,
    );
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_chirp_mass", &rows, 0, false),
        attr("z", &rows, 1, false),
        attr("q", &rows, 2, false),
        attr("chi_eff", &rows, 3, false),
    ];
    Some((rows, specs))
}

fn load_pantheon(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("PantheonPlusSH0ES.dat");
    if !path.exists() {
        return None;
    }
    let sne = data_core::catalogs::pantheon::parse_pantheon_dat(&path).ok()?;
    // The light curves of one supernova from several surveys are rows of their own; the first complete one stands.
    let mut seen = std::collections::HashSet::new();
    let mut rows = Vec::new();
    for s in &sne {
        if ![s.z_cmb, s.mu, s.x1, s.c].iter().all(|v| v.is_finite()) {
            continue;
        }
        assert!(!s.cid.trim().is_empty(), "a supernova without a name");
        if s.z_cmb < 0.01 || !seen.insert(s.cid.trim()) {
            continue;
        }
        rows.push(vec![s.z_cmb, s.mu, s.x1, s.c]);
    }
    keep_complete_rows("Pantheon+ SN Ia", sne.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("z_cmb", &rows, 0, false),
        attr("mu", &rows, 1, false),
        attr("x1", &rows, 2, false),
        attr("c", &rows, 3, false),
    ];
    Some((rows, specs))
}

fn load_gaia(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("gaia_dr3_nearby.csv");
    if !path.exists() {
        return None;
    }
    let stars = data_core::catalogs::gaia::parse_gaia_csv(&path).ok()?;
    let mut rows = Vec::new();
    for s in &stars {
        if s.parallax.is_nan()
            || s.pmra.is_nan()
            || s.pmdec.is_nan()
            || s.radial_velocity.is_nan()
            || s.phot_g_mean_mag.is_nan()
            || s.bp_rp.is_nan()
        {
            continue;
        }
        rows.push(vec![
            s.parallax,
            s.pmra,
            s.pmdec,
            s.radial_velocity,
            s.phot_g_mean_mag,
            s.bp_rp,
        ]);
    }
    keep_complete_rows("Gaia DR3 Stars", stars.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("parallax", &rows, 0, false),
        attr("pmra", &rows, 1, false),
        attr("pmdec", &rows, 2, false),
        attr("rv", &rows, 3, false),
        attr("G_mag", &rows, 4, false),
        attr("bp_rp", &rows, 5, false),
    ];
    Some((rows, specs))
}

fn release_year_feature(value: &str) -> Option<f64> {
    parse_release_time(value).map(|dt| dt.year() as f64)
}

fn load_jwst(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("jwst_public_observations.csv");
    if !path.exists() {
        return None;
    }
    let observations = data_core::catalogs::jwst::parse_jwst_public_metadata_csv(&path).ok()?;
    let mut rows = Vec::new();
    for row in &observations {
        // The archives give a planned observation no release date; a year of 0 would set the lower bound of the column.
        let Some(release_year) = release_year_feature(&row.t_obs_release) else {
            continue;
        };
        if !row.s_ra.is_finite() || !row.s_dec.is_finite() {
            continue;
        }
        rows.push(vec![
            row.s_ra,
            row.s_dec,
            release_year,
            filter_count(&row.filters),
            row.proposal_id.parse::<f64>().unwrap_or(f64::NAN),
            row.calib_level.parse::<f64>().unwrap_or(f64::NAN),
        ]);
    }
    keep_complete_rows("JWST Public Metadata", observations.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("ra", &rows, 0, false),
        attr("dec", &rows, 1, false),
        attr("release_year", &rows, 2, false),
        attr("filter_count", &rows, 3, false),
        attr("proposal_id", &rows, 4, false),
        attr("calib_level", &rows, 5, false),
    ];
    Some((rows, specs))
}

fn load_hst(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("hst_public_observations.csv");
    if !path.exists() {
        return None;
    }
    let observations = data_core::catalogs::hst::parse_hst_public_metadata_csv(&path).ok()?;
    let mut rows = Vec::new();
    for row in &observations {
        // The archives give a planned observation no release date; a year of 0 would set the lower bound of the column.
        let Some(release_year) = release_year_feature(&row.t_obs_release) else {
            continue;
        };
        if !row.s_ra.is_finite() || !row.s_dec.is_finite() {
            continue;
        }
        rows.push(vec![
            row.s_ra,
            row.s_dec,
            release_year,
            filter_count(&row.filters),
            row.proposal_id.parse::<f64>().unwrap_or(f64::NAN),
            row.calib_level.parse::<f64>().unwrap_or(f64::NAN),
        ]);
    }
    keep_complete_rows("HST Public Metadata", observations.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("ra", &rows, 0, false),
        attr("dec", &rows, 1, false),
        attr("release_year", &rows, 2, false),
        attr("filter_count", &rows, 3, false),
        attr("proposal_id", &rows, 4, false),
        attr("calib_level", &rows, 5, false),
    ];
    Some((rows, specs))
}

/// Parse sexagesimal RA "HH MM SS.S" to decimal degrees.
fn parse_ra_sexa(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 2 {
        return s.trim().parse().ok();
    }
    let h: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let sec: f64 = if parts.len() >= 3 {
        parts[2].parse().ok()?
    } else {
        0.0
    };
    Some((h + m / 60.0 + sec / 3600.0) * 15.0)
}

/// Parse sexagesimal Dec "[+-]DD MM SS" to decimal degrees.
fn parse_dec_sexa(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 2 {
        return s.trim().parse().ok();
    }
    let d: f64 = parts[0].parse().ok()?;
    let m: f64 = parts[1].parse().ok()?;
    let sec: f64 = if parts.len() >= 3 {
        parts[2].parse().ok()?
    } else {
        0.0
    };
    let sign = if d < 0.0 || parts[0].starts_with('-') {
        -1.0
    } else {
        1.0
    };
    Some(sign * (d.abs() + m / 60.0 + sec / 3600.0))
}

fn load_fermi_gbm(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("fermi_gbm_grbs.csv");
    if !path.exists() {
        return None;
    }
    let content = std::fs::read_to_string(&path).ok()?;
    let mut rows = Vec::new();
    let mut header_seen = false;
    let mut idx_t90 = None;
    let mut idx_fluence = None;
    let mut idx_ra = None;
    let mut idx_dec = None;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !header_seen {
            let cols: Vec<&str> = trimmed.split(',').collect();
            for (i, c) in cols.iter().enumerate() {
                let lc = c.trim().to_lowercase();
                match lc.as_str() {
                    "t90" => idx_t90 = Some(i),
                    "fluence" => idx_fluence = Some(i),
                    "ra" => idx_ra = Some(i),
                    "dec" => idx_dec = Some(i),
                    _ => {}
                }
            }
            header_seen = true;
            continue;
        }
        let fields: Vec<&str> = trimmed.split(',').collect();
        let parse_num = |idx: Option<usize>| -> Option<f64> {
            idx.and_then(|i| fields.get(i)).and_then(|s| {
                let s = s.trim();
                if s.is_empty() || s == "NaN" {
                    None
                } else {
                    s.parse().ok()
                }
            })
        };
        let t90 = parse_num(idx_t90);
        let fluence = parse_num(idx_fluence);
        // RA/Dec are sexagesimal in HEASARC Fermi GBM data
        let ra = idx_ra
            .and_then(|i| fields.get(i))
            .and_then(|s| parse_ra_sexa(s));
        let dec = idx_dec
            .and_then(|i| fields.get(i))
            .and_then(|s| parse_dec_sexa(s));

        if let (Some(t90), Some(fluence), Some(ra), Some(dec)) = (t90, fluence, ra, dec)
            && t90 > 0.0
            && fluence > 0.0
        {
            rows.push(vec![t90.log10(), fluence.log10(), ra, dec]);
        }
    }
    keep_complete_rows("Fermi GBM GRBs", content.lines().skip(1).count(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_t90", &rows, 0, false),
        attr("log_fluence", &rows, 1, false),
        attr("ra", &rows, 2, false),
        attr("dec", &rows, 3, false),
    ];
    Some((rows, specs))
}

fn load_mcgill(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("mcgill_magnetars.csv");
    if !path.exists() {
        return None;
    }
    let magnetars = data_core::catalogs::mcgill::parse_mcgill_csv(&path).ok()?;
    let mut rows = Vec::new();
    for magnetar in &magnetars {
        if magnetar.ra.is_finite()
            && magnetar.dec.is_finite()
            && magnetar.period.is_finite()
            && magnetar.b_dipole.is_finite()
            && magnetar.period > 0.0
            && magnetar.b_dipole > 0.0
        {
            rows.push(vec![
                magnetar.period.log10(),
                magnetar.b_dipole.log10(),
                magnetar.ra,
                magnetar.dec,
            ]);
        }
    }
    keep_complete_rows("McGill Magnetars", magnetars.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("log_period", &rows, 0, false),
        attr("log_B_dipole", &rows, 1, false),
        attr("ra", &rows, 2, false),
        attr("dec", &rows, 3, false),
    ];
    Some((rows, specs))
}

fn load_sdss(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("sdss_dr18_quasars.csv");
    if !path.exists() {
        return None;
    }
    let qsos = data_core::catalogs::sdss::parse_sdss_quasar_csv(&path).ok()?;
    let mut rows = Vec::new();
    for q in &qsos {
        if q.z.is_nan()
            || q.mag_u.is_nan()
            || q.mag_g.is_nan()
            || q.mag_r.is_nan()
            || q.mag_i.is_nan()
        {
            continue;
        }
        if q.z < 0.1 {
            continue;
        }
        rows.push(vec![q.z, q.mag_u, q.mag_g, q.mag_r, q.mag_i]);
    }
    keep_complete_rows("SDSS DR18 Quasars", qsos.len(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("z", &rows, 0, false),
        attr("u_mag", &rows, 1, false),
        attr("g_mag", &rows, 2, false),
        attr("r_mag", &rows, 3, false),
        attr("i_mag", &rows, 4, false),
    ];
    Some((rows, specs))
}

fn load_hipparcos(dir: &Path) -> Option<(Vec<Vec<f64>>, Vec<AttributeSpec>)> {
    let path = dir.join("hip_main.dat");
    if !path.exists() {
        return None;
    }
    // Hipparcos main catalog is pipe-delimited with 78 fields.
    // Field indices (0-based after splitting on '|'):
    //   8: RA (degrees)    9: Dec (degrees)
    //  11: parallax (mas) 12: pmRA (mas/yr)  13: pmDec (mas/yr)
    //   5: Vmag
    let content = std::fs::read_to_string(&path).ok()?;
    let mut rows = Vec::new();
    for line in content.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() < 14 {
            continue;
        }
        let parse = |s: &str| -> Option<f64> {
            let s = s.trim();
            s.parse().ok().filter(|value: &f64| value.is_finite())
        };
        let (Some(plx), Some(pmra), Some(pmdec), Some(vmag), Some(ra), Some(dec)) = (
            parse(fields[11]),
            parse(fields[12]),
            parse(fields[13]),
            parse(fields[5]),
            parse(fields[8]),
            parse(fields[9]),
        ) else {
            continue;
        };
        // Filter: positive parallax, reasonable magnitude
        if plx <= 0.0 || !(-2.0..=20.0).contains(&vmag) {
            continue;
        }
        rows.push(vec![plx, pmra, pmdec, vmag, ra, dec]);
    }
    keep_complete_rows("Hipparcos Stars", content.lines().count(), &mut rows);
    if rows.len() < 10 {
        return None;
    }
    let specs = vec![
        attr("parallax", &rows, 0, false),
        attr("pmra", &rows, 1, false),
        attr("pmdec", &rows, 2, false),
        attr("Vmag", &rows, 3, false),
        attr("ra", &rows, 4, false),
        attr("dec", &rows, 5, false),
    ];
    Some((rows, specs))
}

/// Build an AttributeSpec from data column range.
fn attr(name: &str, data: &[Vec<f64>], col: usize, log_scale: bool) -> AttributeSpec {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for row in data {
        let v = row[col];
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    // Small epsilon to avoid zero range
    if (max - min).abs() < 1e-15 {
        max = min + 1.0;
    }
    AttributeSpec {
        name: name.to_string(),
        min,
        max,
        log_scale,
    }
}

fn run_test(
    name: &str,
    data: &[Vec<f64>],
    specs: &[AttributeSpec],
    n_triples: usize,
    n_perms: usize,
) -> DatasetResult {
    eprintln!(
        "  Testing {} ({} objects, {} attributes)...",
        name,
        data.len(),
        specs.len()
    );

    // For large datasets, subsample to keep runtime reasonable
    let max_n = 5000;
    let (test_data, actual_n) = if data.len() > max_n {
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(42);
        let mut indices: Vec<usize> = (0..data.len()).collect();
        indices.shuffle(&mut rng);
        indices.truncate(max_n);
        let sub: Vec<Vec<f64>> = indices.iter().map(|&i| data[i].clone()).collect();
        (sub, max_n)
    } else {
        (data.to_vec(), data.len())
    };

    // Rebuild specs from subsampled data
    let sub_specs: Vec<AttributeSpec> = specs
        .iter()
        .enumerate()
        .map(|(col, s)| {
            let mut a = attr(&s.name, &test_data, col, s.log_scale);
            a.log_scale = s.log_scale;
            a
        })
        .collect();

    let encoder = BaireEncoder::new(sub_specs, 10, 4);
    let result: BaireTestResult =
        euclidean_ultrametric_test(&encoder, &test_data, n_triples, n_perms, 12345);

    let verdict = if result.p_value <= 0.005 {
        "PASS"
    } else {
        "FAIL"
    };

    eprintln!(
        "    N={}, frac={:.4}, null={:.4}, p={:.3} -> {}",
        actual_n, result.ultrametric_fraction, result.null_fraction_mean, result.p_value, verdict
    );

    DatasetResult {
        name: name.to_string(),
        n_objects: actual_n,
        attributes: specs
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join("+"),
        um_fraction: result.ultrametric_fraction,
        null_mean: result.null_fraction_mean,
        null_std: result.null_fraction_std,
        p_value: result.p_value,
        verdict: verdict.to_string(),
    }
}

fn main() {
    let args = Args::parse();
    if args.catalog_cube_only && args.catalog_cube_json.is_none() {
        eprintln!("--catalog-cube-only requires --catalog-cube-json");
        std::process::exit(2);
    }
    let dir = Path::new(&args.data_dir);
    let catalog_feature_mode = CatalogCubeFeatureMode::parse(&args.catalog_feature_mode)
        .unwrap_or_else(|err| {
            eprintln!("{err}");
            std::process::exit(2);
        });

    // Auto-detect GPU.  Only attempted when the `gpu` feature is compiled in.
    #[cfg(feature = "gpu")]
    let gpu: Option<Arc<GpuUltrametricEngine>> = if args.no_gpu {
        eprintln!("GPU disabled by --no-gpu flag");
        None
    } else {
        match GpuUltrametricEngine::try_new() {
            Some(engine) => {
                eprintln!("GPU: CUDA device detected, using GPU acceleration");
                Some(Arc::new(engine))
            }
            None => {
                eprintln!("GPU: no CUDA device found, using CPU fallback");
                None
            }
        }
    };
    // Without the `gpu` feature there is no CUDA backend; always use CPU.
    #[cfg(not(feature = "gpu"))]
    let gpu: Option<Arc<GpuUltrametricEngine>> = None;

    // Set n_triples: GPU default 10M, CPU default 100K
    let n_triples = args
        .n_triples
        .unwrap_or(if gpu.is_some() { 10_000_000 } else { 100_000 });
    eprintln!("n_triples: {}", n_triples);

    // Load and test each dataset
    let loaders: Vec<(&str, LoaderFn)> = vec![
        ("CHIME/FRB Cat 2", Box::new(load_chime_frb)),
        ("ATNF Pulsars", Box::new(load_atnf_pulsars)),
        ("McGill Magnetars", Box::new(load_mcgill)),
        ("GWOSC GW Events", Box::new(load_gwtc3)),
        ("Pantheon+ SN Ia", Box::new(load_pantheon)),
        ("Gaia DR3 Stars", Box::new(load_gaia)),
        ("JWST Public Metadata", Box::new(load_jwst)),
        ("HST Public Metadata", Box::new(load_hst)),
        ("SDSS DR18 Quasars", Box::new(load_sdss)),
        ("Fermi GBM GRBs", Box::new(load_fermi_gbm)),
        ("Hipparcos Stars", Box::new(load_hipparcos)),
    ];

    if args.dependence_nulls {
        run_dependence_nulls(&args, n_triples, dir, &loaders);
    } else if args.explore {
        run_exploration(
            &args,
            n_triples,
            dir,
            &loaders,
            gpu.as_ref(),
            catalog_feature_mode,
        );
    } else {
        run_standard(&args, n_triples, dir, &loaders, catalog_feature_mode);
    }
}

fn run_standard(
    args: &Args,
    n_triples: usize,
    dir: &Path,
    loaders: &[(&str, LoaderFn)],
    catalog_feature_mode: CatalogCubeFeatureMode,
) {
    eprintln!("=== Cross-Dataset Ultrametric Analysis ===");
    eprintln!("  Direction 2: Multi-Attribute Euclidean Ultrametricity");
    eprintln!();

    let mut results: Vec<DatasetResult> = Vec::new();

    if !args.catalog_cube_only {
        for (name, loader) in loaders {
            if !dataset_selected(name, &args.dataset_filter) {
                continue;
            }
            match loader(dir) {
                Some((mut data, specs)) => {
                    if args.distinct_rows && !reduce_to_distinct_rows(name, &mut data) {
                        continue;
                    }
                    let r = run_test(name, &data, &specs, n_triples, args.n_permutations);
                    results.push(r);
                }
                None => {
                    eprintln!("  {} -- data not available, skipping", name);
                }
            }
        }
    }

    if let Some(cube_json) = &args.catalog_cube_json {
        match load_catalog_cube_datasets(cube_json, catalog_feature_mode) {
            Ok(datasets) => {
                for (name, mut data, specs) in datasets {
                    if !dataset_selected(&name, &args.dataset_filter) {
                        continue;
                    }
                    if args.distinct_rows && !reduce_to_distinct_rows(&name, &mut data) {
                        continue;
                    }
                    let r = run_test(&name, &data, &specs, n_triples, args.n_permutations);
                    results.push(r);
                }
            }
            Err(err) => {
                eprintln!(
                    "  Catalog feature cube {} -- failed to load, skipping: {err}",
                    cube_json.display()
                );
            }
        }
    }

    eprintln!();

    if args.json {
        print_json(&results);
    } else {
        print_table(&results);
    }

    write_csv(&args.output, &results);
}

/// Share of the reference bandwidth. The null keeps structure wider than the blur (stats_core, copula).
const BLUR: f64 = 0.25;
const DEPENDENCE_NULLS: [&str; 3] = ["shuffled", "copula", "blurred"];

fn run_dependence_nulls(args: &Args, n_triples: usize, dir: &Path, loaders: &[(&str, LoaderFn)]) {
    let mut rows: Vec<(String, String, usize, [NullComparison; 3])> = Vec::new();
    for (name, loader) in loaders {
        if !dataset_selected(name, &args.dataset_filter) {
            continue;
        }
        let Some((data, specs)) = loader(dir) else {
            eprintln!("  {name} -- data not available, skipping");
            continue;
        };
        eprintln!("  {name}: {} objects", data.len());
        let subsets = attribute_subsets(specs.len(), 2);
        rows.par_extend(subsets.par_iter().enumerate().map(|(index, subset)| {
            let (data, specs) = project_data(&data, &specs, subset);
            let label: Vec<&str> = specs.iter().map(|s| s.name.as_str()).collect();
            let label = label.join("+");
            let encoder = BaireEncoder::new(specs, 10, 4);
            let (cols, n, d) = normalize_data_column_major(&encoder, &data);
            let seed = 12345 + index as u64 * 10_000;
            let compare = |draw: &(dyn Fn(&mut rand_chacha::ChaCha8Rng) -> Vec<f64> + Sync)| {
                compare_with_null(&cols, (n, d), n_triples, args.n_permutations, seed, draw)
            };
            let copula = CopulaNull::new(&cols, n, d, None);
            let blurred = CopulaNull::new(&cols, n, d, Some(BLUR * reference_bandwidth(n, d)));
            let results = [
                compare(&|rng| {
                    let mut table = cols.clone();
                    table.chunks_exact_mut(n).for_each(|col| col.shuffle(rng));
                    table
                }),
                compare(&|rng| copula.sample(rng)),
                compare(&|rng| blurred.sample(rng)),
            ];
            (name.to_string(), label, n, results)
        }));
    }
    let corrected: Vec<_> = (0..DEPENDENCE_NULLS.len())
        .map(|k| {
            let p: Vec<f64> = rows.iter().map(|row| row.3[k].p_value).collect();
            benjamini_hochberg(&p, 0.05)
        })
        .collect();
    let mut text = String::from("dataset,subset,n_objects,fraction");
    for null in DEPENDENCE_NULLS {
        text += &format!(",{null}_excess,{null}_std,{null}_p,{null}_adj_p");
    }
    text.push('\n');
    for (i, (name, subset, n, results)) in rows.iter().enumerate() {
        text += &format!("{name},{subset},{n},{:.6}", results[0].fraction);
        for (k, c) in results.iter().enumerate() {
            text += &format!(
                ",{:.6},{:.6},{:.6},{:.6}",
                c.fraction - c.null_mean,
                c.null_std,
                c.p_value,
                corrected[k].adjusted_p_values[i]
            );
        }
        text.push('\n');
    }
    if let Some(parent) = args.output.parent() {
        fs::create_dir_all(parent).expect("create the directory of the output");
    }
    fs::write(&args.output, text).expect("write the table of the three nulls");
    eprintln!("Results written to {}", args.output.display());
}

fn run_exploration(
    args: &Args,
    n_triples: usize,
    dir: &Path,
    loaders: &[(&str, LoaderFn)],
    gpu: Option<&Arc<GpuUltrametricEngine>>,
    catalog_feature_mode: CatalogCubeFeatureMode,
) {
    let mode = if gpu.is_some() { "GPU" } else { "CPU" };
    eprintln!("=== Ultrametric EXPLORATION Mode ({}) ===", mode);
    eprintln!("  Sweeping: attribute subsets x metrics x linkage methods");
    eprintln!("  Triples per test: {}", n_triples);
    eprintln!("  Correction: Benjamini-Hochberg FDR at 0.05");
    eprintln!();

    let mut all_rows: Vec<ExploreRow> = Vec::new();

    if !args.catalog_cube_only {
        for (name, loader) in loaders {
            if !dataset_selected(name, &args.dataset_filter) {
                continue;
            }
            match loader(dir) {
                Some((data, specs)) => {
                    eprintln!(
                        "  Exploring {} ({} objects, {} attrs -> {} subsets)...",
                        name,
                        data.len(),
                        specs.len(),
                        attribute_subsets(specs.len(), 2).len(),
                    );
                    let rows =
                        explore_dataset(name, &data, &specs, n_triples, args.n_permutations, gpu);
                    eprintln!("    {} tests generated", rows.len());
                    all_rows.extend(rows);
                }
                None => {
                    eprintln!("  {} -- data not available, skipping", name);
                }
            }
        }
    }

    if let Some(cube_json) = &args.catalog_cube_json {
        match load_catalog_cube_datasets(cube_json, catalog_feature_mode) {
            Ok(datasets) => {
                for (name, data, specs) in datasets {
                    if !dataset_selected(&name, &args.dataset_filter) {
                        continue;
                    }
                    eprintln!(
                        "  Exploring {} ({} objects, {} attrs -> {} subsets)...",
                        name,
                        data.len(),
                        specs.len(),
                        attribute_subsets(specs.len(), 2).len(),
                    );
                    let rows =
                        explore_dataset(&name, &data, &specs, n_triples, args.n_permutations, gpu);
                    eprintln!("    {} tests generated", rows.len());
                    all_rows.extend(rows);
                }
            }
            Err(err) => {
                eprintln!(
                    "  Catalog feature cube {} -- failed to load, skipping: {err}",
                    cube_json.display()
                );
            }
        }
    }

    // Apply BH-FDR correction across ALL tests
    let raw_ps: Vec<f64> = all_rows.iter().map(|r| r.raw_p).collect();
    let fdr = benjamini_hochberg(&raw_ps, 0.05);

    for (i, row) in all_rows.iter_mut().enumerate() {
        row.adj_p = fdr.adjusted_p_values[i];
        row.significant = fdr.significant[i];
    }

    // Sort by adjusted p-value (most significant first)
    all_rows.sort_by(|a, b| {
        a.adj_p
            .partial_cmp(&b.adj_p)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Print ranked table
    eprintln!();
    println!(
        "{:<22} {:<25} {:<20} {:>6} {:>10} {:>10} {:>8} {:>8} {:>4}",
        "Dataset", "Subset", "Metric", "N", "Value", "Effect", "raw_p", "adj_p", "Sig"
    );
    println!("{}", "-".repeat(135));
    for row in &all_rows {
        let sig_mark = if row.significant { "*" } else { "" };
        println!(
            "{:<22} {:<25} {:<20} {:>6} {:>10.4} {:>10.4} {:>8.4} {:>8.4} {:>4}",
            row.dataset,
            row.subset,
            row.metric,
            row.n_objects,
            row.value,
            row.effect_size,
            row.raw_p,
            row.adj_p,
            sig_mark,
        );
    }

    println!();
    println!(
        "Total tests: {}  Significant (FDR<0.05): {}",
        all_rows.len(),
        fdr.n_significant,
    );

    // Write exploration CSV
    let explore_path = args.output.with_file_name("c071g_exploration.csv");
    let mut wtr = std::fs::File::create(&explore_path).expect("Failed to create CSV");
    use std::io::Write;
    writeln!(
        wtr,
        "dataset,subset,metric,n_objects,value,null_mean,effect_size,raw_p,adj_p,significant"
    )
    .expect("CSV header");
    for row in &all_rows {
        writeln!(
            wtr,
            "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
            row.dataset,
            row.subset,
            row.metric,
            row.n_objects,
            row.value,
            row.null_mean,
            row.effect_size,
            row.raw_p,
            row.adj_p,
            row.significant,
        )
        .expect("CSV row");
    }
    eprintln!("Exploration results written to {}", explore_path.display());
}

fn print_table(results: &[DatasetResult]) {
    println!(
        "{:<22} {:>7} {:<30} {:>10} {:>10} {:>8} {:>8}",
        "Dataset", "N", "Attributes", "UM_frac", "Null_mean", "p-value", "Verdict"
    );
    println!("{}", "-".repeat(100));
    for r in results {
        println!(
            "{:<22} {:>7} {:<30} {:>10.4} {:>10.4} {:>8.3} {:>8}",
            r.name, r.n_objects, r.attributes, r.um_fraction, r.null_mean, r.p_value, r.verdict
        );
    }
    println!();

    let pass_count = results.iter().filter(|r| r.verdict == "PASS").count();
    let total = results.len();
    println!(
        "Summary: {}/{} datasets show significant ultrametric structure (p<=0.005)",
        pass_count, total
    );
}

fn print_json(results: &[DatasetResult]) {
    println!("[");
    for (i, r) in results.iter().enumerate() {
        let comma = if i < results.len() - 1 { "," } else { "" };
        println!(
            "  {{\"dataset\": \"{}\", \"n\": {}, \"attributes\": \"{}\", \
             \"um_fraction\": {:.6}, \"null_mean\": {:.6}, \"null_std\": {:.6}, \
             \"p_value\": {:.4}, \"verdict\": \"{}\"}}{}",
            r.name,
            r.n_objects,
            r.attributes,
            r.um_fraction,
            r.null_mean,
            r.null_std,
            r.p_value,
            r.verdict,
            comma
        );
    }
    println!("]");
}

fn write_csv(path: &Path, results: &[DatasetResult]) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let mut out = String::from(
        "dataset,n_objects,attributes,um_fraction,null_mean,null_std,p_value,verdict\n",
    );
    for r in results {
        out.push_str(&format!(
            "{},{},{},{:.6},{:.6},{:.6},{:.4},{}\n",
            r.name,
            r.n_objects,
            r.attributes,
            r.um_fraction,
            r.null_mean,
            r.null_std,
            r.p_value,
            r.verdict
        ));
    }
    std::fs::write(path, &out).unwrap_or_else(|e| {
        eprintln!("WARNING: Could not write CSV to {}: {}", path.display(), e);
    });
    eprintln!("Results written to {}", path.display());
}

/// Keeps distinct rows and says how many went; false where fewer than 10 are left, too few to test.
fn reduce_to_distinct_rows(name: &str, data: &mut Vec<Vec<f64>>) -> bool {
    let total = data.len();
    keep_distinct_rows(data);
    let distinct = data.len();
    eprintln!("  {name} -- {distinct} of {total} rows are distinct");
    distinct >= 10
}

/// Keep the first of each set of equal rows; adding 0 turns -0 into 0.
fn keep_distinct_rows(data: &mut Vec<Vec<f64>>) {
    let mut seen = std::collections::HashSet::new();
    data.retain(|row| {
        seen.insert(
            row.iter()
                .map(|value| (value + 0.0).to_bits())
                .collect::<Vec<_>>(),
        )
    });
}

fn load_catalog_cube_datasets(
    cube_json: &Path,
    feature_mode: CatalogCubeFeatureMode,
) -> anyhow::Result<Vec<CatalogCubeDataset>> {
    let cube: CatalogFeatureCube = parse_catalog_feature_cube_json(&fs::read(cube_json)?)?;
    let mut grouped: std::collections::BTreeMap<String, Vec<&data_core::CatalogFeatureRow>> =
        std::collections::BTreeMap::new();
    for row in &cube.rows {
        grouped.entry(row.dataset.clone()).or_default().push(row);
    }

    let mut datasets = Vec::new();
    for (dataset, rows) in grouped {
        let table: Vec<Vec<Option<f64>>> = rows
            .iter()
            .map(|row| {
                let selected = match feature_mode {
                    CatalogCubeFeatureMode::Raw => &row.features,
                    CatalogCubeFeatureMode::Residualized => {
                        row.residualized_features.as_ref().unwrap_or(&row.features)
                    }
                };
                let mut values: Vec<Option<f64>> = selected.iter().copied().map(Some).collect();
                values.extend([
                    row.ra_deg,
                    row.dec_deg,
                    row.time_utc.as_deref().and_then(release_year_feature),
                    row.redshift,
                    row.distance_proxy,
                ]);
                values
            })
            .collect();
        let (kept, matrix) = complete_rows(&table);
        if kept.len() < table.len() {
            eprintln!(
                "  {dataset} -- {} of {} rows lack a feature and are left out",
                table.len() - kept.len(),
                table.len()
            );
        }
        if matrix.len() < 10 {
            eprintln!("  {dataset} -- {} rows are too few to test", matrix.len());
            continue;
        }

        let mut specs = cube
            .manifest
            .channels
            .iter()
            .enumerate()
            .map(|(idx, channel)| {
                let name = match feature_mode {
                    CatalogCubeFeatureMode::Raw => format!("cube:{}", channel.name),
                    CatalogCubeFeatureMode::Residualized => {
                        format!("cube:residualized:{}", channel.name)
                    }
                };
                attr(&name, &matrix, idx, false)
            })
            .collect::<Vec<_>>();
        let base = cube.manifest.channels.len();
        specs.push(attr("cube:ra_deg", &matrix, base, false));
        specs.push(attr("cube:dec_deg", &matrix, base + 1, false));
        specs.push(attr("cube:time_year", &matrix, base + 2, false));
        specs.push(attr("cube:redshift", &matrix, base + 3, false));
        specs.push(attr("cube:distance_proxy", &matrix, base + 4, false));

        let dataset_name = match feature_mode {
            CatalogCubeFeatureMode::Raw => format!("{dataset} [Catalog Cube Raw]"),
            CatalogCubeFeatureMode::Residualized => {
                format!("{dataset} [Catalog Cube Residualized]")
            }
        };
        datasets.push((dataset_name, matrix, specs));
    }
    Ok(datasets)
}

#[cfg(test)]
mod tests {
    use super::{
        CatalogCubeFeatureMode, keep_complete_rows, keep_distinct_rows, load_catalog_cube_datasets,
        load_gwosc_csv, load_hst, load_jwst, parse_dec_sexa, parse_ra_sexa,
        reduce_to_distinct_rows,
    };

    #[test]
    fn a_cube_row_without_a_date_or_a_feature_is_left_out() {
        let row = |id: usize| {
            let time = if id == 0 {
                "null"
            } else {
                "\"2022-08-09T12:00:00Z\""
            };
            let feature = if id == 1 {
                "null".to_string()
            } else {
                format!("{id}.5")
            };
            format!(
                r#"{{"cube_name":"c","dataset":"D","record_id":"{id}","modality":"m","ra_deg":{id}.0,"dec_deg":1.0,"time_utc":{time},"redshift":null,"distance_proxy":null,"program_id":null,"instrument":null,"features":[{feature}]}}"#
            )
        };
        let rows = (0..12).map(row).collect::<Vec<_>>().join(",");
        let text = format!(
            r#"{{"manifest":{{"cube_name":"c","generated_at_utc":"","row_count":12,"dataset_names":["D"],"source_paths":[],"notes":[],"channels":[{{"name":"f0","description":"","unit":null,"role":"r"}}]}},"rows":[{rows}]}}"#
        );
        let file = tempfile::NamedTempFile::new().expect("temporary file");
        std::fs::write(file.path(), text).expect("cube");
        let datasets =
            load_catalog_cube_datasets(file.path(), CatalogCubeFeatureMode::Raw).expect("cube");
        let (_, matrix, _) = &datasets[0];
        assert_eq!(matrix.len(), 10);
        assert_eq!((matrix[0][0], matrix[0][1]), (2.5, 2.0));
        assert!(matrix.iter().all(|row| row[3] > 2000.0));
    }

    #[test]
    fn an_observation_without_a_release_date_gives_no_row() {
        let dir = tempfile::tempdir().expect("temporary directory");
        for (name, mission) in [("jwst", "JWST"), ("hst", "HST")] {
            let mut text = String::from(
                "obsid,obs_collection,proposal_id,target_name,s_ra,s_dec,t_obs_release,filters,instrument_name,dataproduct_type,calib_level\n",
            );
            let dates = ["59800.5", "2022-08-09T12:00:00", "", "TBD", "NaN"];
            for id in 0..30 {
                let date = dates[id % 5];
                text += &format!("{id},{mission},{id},T,{id}.5,-3.0,{date},A;B,CAM,image,3\n");
            }
            let path = dir.path().join(format!("{name}_public_observations.csv"));
            std::fs::write(path, text).expect("table");
        }
        for (rows, specs) in [
            load_jwst(dir.path()).expect("jwst rows"),
            load_hst(dir.path()).expect("hst rows"),
        ] {
            assert_eq!(rows.len(), 12);
            let year = specs
                .iter()
                .find(|spec| spec.name == "release_year")
                .expect("year");
            assert_eq!(year.min, 2022.0);
            assert!(rows.iter().all(|row| row[3] == 2.0));
        }
    }

    #[test]
    fn a_row_that_is_not_finite_is_dropped() {
        let mut rows = vec![vec![1.0], vec![f64::INFINITY], vec![f64::NAN]];
        keep_complete_rows("test", 3, &mut rows);
        assert_eq!(rows, [[1.0]]);
        assert!(!reduce_to_distinct_rows("test", &mut rows));
    }

    #[test]
    fn equal_rows_count_once() {
        let mut data = vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
            vec![1.0, 2.0],
            vec![1.0, 4.0],
            vec![0.0, 4.0],
            vec![-0.0, 4.0],
        ];
        keep_distinct_rows(&mut data);
        assert_eq!(data, [[1.0, 2.0], [3.0, 4.0], [1.0, 4.0], [0.0, 4.0]]);
    }

    #[test]
    fn an_event_without_a_spin_gives_no_row() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let mut text =
            String::from("mass_1_source,mass_2_source,chirp_mass_source,redshift,chi_eff\n");
        for id in 0..24 {
            let spin = ["0.1", "NaN", "None"][id % 3];
            text += &format!("{}.0,20.0,25.0,0.2,{spin}\n", 30 + id);
        }
        let path = dir.path().join("gwosc_all_events.csv");
        std::fs::write(&path, &text).expect("table");
        assert!(load_gwosc_csv(&path).is_none());
        std::fs::write(&path, text.replace("None", "0.0")).expect("table");
        let (rows, _) = load_gwosc_csv(&path).expect("rows");
        assert_eq!(rows.len(), 16);
    }

    #[test]
    fn a_malformed_second_gives_no_angle() {
        assert_eq!(parse_ra_sexa("12 30"), Some(187.5));
        assert_eq!(parse_ra_sexa("12 30 x"), None);
        assert_eq!(parse_dec_sexa("-10 30 x"), None);
    }
}
