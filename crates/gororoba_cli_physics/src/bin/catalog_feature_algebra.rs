use algebra_analysis::spectrum_solvers::symmetric_eigenvalues_sorted;
use anyhow::{Context, Result};
use cd_kernel::{cd_associator_norm, cd_norm_sq};
use chrono::{Datelike, Utc};
use clap::Parser;
use data_core::{
    CatalogFeatureChannel, CatalogFeatureCube, complete_rows, parse::parse_release_time,
    parse_catalog_feature_cube_json,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const ALGEBRA_DIM: usize = 16;

#[derive(Parser, Debug)]
#[command(
    name = "catalog-feature-algebra",
    about = "Compute generic algebraic and manifold-shape summaries from a catalog feature cube"
)]
struct Cli {
    #[arg(long)]
    cube_json: PathBuf,

    #[arg(long, default_value = "raw")]
    feature_mode: String,

    #[arg(long = "dataset-filter")]
    dataset_filters: Vec<String>,

    #[arg(long)]
    max_rows_per_dataset: Option<usize>,

    #[arg(long, default_value_t = 32)]
    null_permutations: usize,

    #[arg(long, default_value = "default")]
    vector_mode: String,

    #[arg(long)]
    ultrametric_csv: Option<PathBuf>,

    #[arg(long)]
    null_classification_out: Option<PathBuf>,

    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
struct DatasetSummary {
    dataset: String,
    row_count: usize,
    /// Rows without a feature that other rows of the dataset hold; the summary leaves them out.
    incomplete_row_count: usize,
    feature_channel_count: usize,
    modality_count: usize,
    mean_norm_sq: f64,
    mean_associator_norm: f64,
    max_associator_norm: f64,
    null_mean_associator_norm: f64,
    null_std_associator_norm: f64,
    null_p_value: f64,
    survives_residualized_null: bool,
    covariance_trace: f64,
    effective_rank: f64,
    participation_ratio: f64,
    centered_feature_energy: f64,
    dominant_channel: String,
    dominant_channel_mean_abs: f64,
}

#[derive(Debug, Serialize)]
struct Report {
    generated_at_utc: String,
    cube_json: String,
    cube_name: String,
    feature_mode: String,
    vector_mode: String,
    dataset_count: usize,
    channel_names: Vec<String>,
    datasets: Vec<DatasetSummary>,
}

#[derive(Debug, Serialize)]
struct NullClassificationRow {
    dataset: String,
    algebra_survives_residualized_null: bool,
    ultrametric_survives_residualized_null: bool,
    classification: String,
    notes: Vec<String>,
}

#[derive(Debug, Serialize)]
struct NullClassificationReport {
    generated_at_utc: String,
    cube_json: String,
    feature_mode: String,
    vector_mode: String,
    rows: Vec<NullClassificationRow>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let feature_mode = FeatureMode::parse(&cli.feature_mode)?;
    let out = cli.out.unwrap_or_else(|| {
        let date = Utc::now().date_naive();
        PathBuf::from("reports").join(format!("catalog_feature_algebra_survey-core_{}.toml", date))
    });
    let null_classification_out = cli.null_classification_out.unwrap_or_else(|| {
        let date = Utc::now().date_naive();
        PathBuf::from("reports").join(format!(
            "catalog_feature_null_classification_survey-core_{}.toml",
            date
        ))
    });
    let cube: CatalogFeatureCube = parse_catalog_feature_cube_json(
        &fs::read(&cli.cube_json).with_context(|| format!("read {}", cli.cube_json.display()))?,
    )
    .with_context(|| format!("parse {}", cli.cube_json.display()))?;
    let vector_mode = VectorMode::parse(&cli.vector_mode)?;
    let report = summarize_cube(
        &cube,
        &cli.cube_json,
        feature_mode,
        vector_mode,
        cli.null_permutations,
        &cli.dataset_filters,
        cli.max_rows_per_dataset,
    );
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, toml::to_string_pretty(&report)?)
        .with_context(|| format!("write {}", out.display()))?;
    if let Some(ultrametric_csv) = &cli.ultrametric_csv {
        if let Some(parent) = null_classification_out.parent() {
            fs::create_dir_all(parent)?;
        }
        let classification = classify_null_results(
            &report,
            ultrametric_csv,
            &cli.cube_json,
            feature_mode,
            vector_mode,
        )?;
        fs::write(
            &null_classification_out,
            toml::to_string_pretty(&classification)?,
        )
        .with_context(|| format!("write {}", null_classification_out.display()))?;
    }
    println!("datasets = {}", report.dataset_count);
    println!("out = {}", out.display());
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FeatureMode {
    Raw,
    Residualized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VectorMode {
    Default,
    SupportBlind,
}

impl VectorMode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "default" => Ok(Self::Default),
            "support-blind" => Ok(Self::SupportBlind),
            other => anyhow::bail!(
                "unsupported vector mode '{other}'; expected default or support-blind"
            ),
        }
    }
}

impl FeatureMode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "raw" => Ok(Self::Raw),
            "residualized" => Ok(Self::Residualized),
            other => {
                anyhow::bail!("unsupported feature mode '{other}'; expected raw or residualized")
            }
        }
    }
}

fn summarize_cube(
    cube: &CatalogFeatureCube,
    cube_json: &Path,
    feature_mode: FeatureMode,
    vector_mode: VectorMode,
    null_permutations: usize,
    dataset_filters: &[String],
    max_rows_per_dataset: Option<usize>,
) -> Report {
    let channel_names = algebra_channel_names(&cube.manifest.channels, feature_mode);
    let mut grouped: BTreeMap<String, Vec<&data_core::CatalogFeatureRow>> = BTreeMap::new();
    for row in &cube.rows {
        if !dataset_selected(&row.dataset, dataset_filters) {
            continue;
        }
        grouped.entry(row.dataset.clone()).or_default().push(row);
    }
    let mut datasets = grouped
        .into_iter()
        .map(|(dataset, mut rows)| {
            if let Some(limit) = max_rows_per_dataset {
                rows.truncate(limit);
            }
            summarize_dataset(
                dataset,
                rows,
                &channel_names,
                feature_mode,
                vector_mode,
                null_permutations,
            )
        })
        .collect::<Vec<_>>();
    datasets.sort_by(|a, b| a.dataset.cmp(&b.dataset));
    Report {
        generated_at_utc: Utc::now().to_rfc3339(),
        cube_json: cube_json.display().to_string(),
        cube_name: cube.manifest.cube_name.clone(),
        feature_mode: match feature_mode {
            FeatureMode::Raw => "raw".to_string(),
            FeatureMode::Residualized => "residualized".to_string(),
        },
        vector_mode: match vector_mode {
            VectorMode::Default => "default".to_string(),
            VectorMode::SupportBlind => "support-blind".to_string(),
        },
        dataset_count: datasets.len(),
        channel_names,
        datasets,
    }
}

fn dataset_selected(dataset: &str, filters: &[String]) -> bool {
    if filters.is_empty() {
        return true;
    }
    let normalized_dataset = normalize_dataset_key(dataset);
    filters
        .iter()
        .map(|value| normalize_dataset_key(value))
        .any(|value| {
            value == normalized_dataset
                || normalized_dataset.contains(&value)
                || value.contains(&normalized_dataset)
        })
}

fn summarize_dataset(
    dataset: String,
    rows: Vec<&data_core::CatalogFeatureRow>,
    channel_names: &[String],
    feature_mode: FeatureMode,
    vector_mode: VectorMode,
    null_permutations: usize,
) -> DatasetSummary {
    let table = rows
        .iter()
        .map(|row| algebra_features(row, feature_mode, vector_mode))
        .collect::<Vec<_>>();
    let (kept, complete) = complete_rows(&table);
    let incomplete_row_count = rows.len() - kept.len();
    let rows: Vec<_> = kept.iter().map(|index| rows[*index]).collect();
    let raw_vectors = complete
        .iter()
        .map(|values| {
            let mut vector = [0.0_f64; ALGEBRA_DIM];
            vector[..values.len()].copy_from_slice(values);
            vector
        })
        .collect::<Vec<_>>();
    let centered_vectors = center_vectors(&raw_vectors);
    let norms = centered_vectors
        .iter()
        .map(|vector| cd_norm_sq(vector))
        .collect::<Vec<_>>();
    let mut associators = Vec::new();
    for triple in centered_vectors.windows(3) {
        associators.push(cd_associator_norm(&triple[0], &triple[1], &triple[2]));
    }
    let null_distribution = null_associator_distribution(&centered_vectors, null_permutations);
    let null_mean_associator_norm = mean(&null_distribution);
    let null_std_associator_norm = stddev(&null_distribution, null_mean_associator_norm);
    let observed_associator = mean(&associators);
    let null_p_value = empirical_upper_tail_p_value(observed_associator, &null_distribution);
    let covariance = covariance_matrix(&centered_vectors);
    let covariance_trace: f64 = (0..ALGEBRA_DIM).map(|i| covariance[i][i]).sum();
    let eigenvalues = symmetric_eigenvalues_sorted(
        &covariance
            .iter()
            .map(|row| row.to_vec())
            .collect::<Vec<_>>(),
    );
    let effective_rank = effective_rank(&eigenvalues);
    let participation_ratio = participation_ratio(&eigenvalues);
    let modality_count = rows
        .iter()
        .map(|row| row.modality.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let centered_feature_energy = mean(
        &centered_vectors
            .iter()
            .map(|vector| vector.iter().take(8).map(|v| v.abs()).sum::<f64>())
            .collect::<Vec<_>>(),
    );
    let channel_means = mean_abs_channels(&centered_vectors);
    let (dominant_idx, dominant_value) = channel_means
        .iter()
        .copied()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap_or((0, 0.0));

    DatasetSummary {
        dataset,
        row_count: rows.len(),
        incomplete_row_count,
        feature_channel_count: rows
            .first()
            .map(|row| selected_features(row, feature_mode).len())
            .unwrap_or(0),
        modality_count,
        mean_norm_sq: mean(&norms),
        mean_associator_norm: observed_associator,
        max_associator_norm: associators.into_iter().fold(0.0, f64::max),
        null_mean_associator_norm,
        null_std_associator_norm,
        null_p_value,
        survives_residualized_null: null_p_value <= 0.05,
        covariance_trace,
        effective_rank,
        participation_ratio,
        centered_feature_energy,
        dominant_channel: channel_names
            .get(dominant_idx)
            .cloned()
            .unwrap_or_else(|| format!("v{dominant_idx}")),
        dominant_channel_mean_abs: dominant_value,
    }
}

fn classify_null_results(
    report: &Report,
    ultrametric_csv: &Path,
    cube_json: &Path,
    feature_mode: FeatureMode,
    vector_mode: VectorMode,
) -> Result<NullClassificationReport> {
    let ultrametric = load_ultrametric_significance(ultrametric_csv)?;
    let mut rows = report
        .datasets
        .iter()
        .map(|dataset| {
            let ultrametric_survives = ultrametric
                .get(&normalize_dataset_key(&dataset.dataset))
                .copied()
                .unwrap_or(false);
            let mut notes = Vec::new();
            if !ultrametric.contains_key(&normalize_dataset_key(&dataset.dataset)) {
                notes.push("dataset_missing_from_ultrametric_report".to_string());
            }
            let classification = if dataset.survives_residualized_null && ultrametric_survives {
                "residual_astrophysical_candidate"
            } else if ultrametric.contains_key(&normalize_dataset_key(&dataset.dataset)) {
                "archive_structure_null"
            } else {
                "inconclusive"
            }
            .to_string();
            NullClassificationRow {
                dataset: dataset.dataset.clone(),
                algebra_survives_residualized_null: dataset.survives_residualized_null,
                ultrametric_survives_residualized_null: ultrametric_survives,
                classification,
                notes,
            }
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.dataset.cmp(&b.dataset));
    Ok(NullClassificationReport {
        generated_at_utc: Utc::now().to_rfc3339(),
        cube_json: cube_json.display().to_string(),
        feature_mode: match feature_mode {
            FeatureMode::Raw => "raw".to_string(),
            FeatureMode::Residualized => "residualized".to_string(),
        },
        vector_mode: match vector_mode {
            VectorMode::Default => "default".to_string(),
            VectorMode::SupportBlind => "support-blind".to_string(),
        },
        rows,
    })
}

/// The features of one row by algebra channel; None where the row holds no value.
fn algebra_features(
    row: &data_core::CatalogFeatureRow,
    feature_mode: FeatureMode,
    vector_mode: VectorMode,
) -> Vec<Option<f64>> {
    let mut out: Vec<Option<f64>> = selected_features(row, feature_mode)
        .iter()
        .take(8)
        .copied()
        .map(Some)
        .collect();
    if matches!(vector_mode, VectorMode::Default) {
        let held =
            |text: &Option<String>| Some(f64::from(text.as_ref().is_some_and(|t| !t.is_empty())));
        let finite = row.features.iter().filter(|value| value.is_finite());
        out.resize(8, None);
        out.extend([
            row.ra_deg.map(|value| value / 180.0),
            row.dec_deg.map(|value| value / 90.0),
            row.time_utc
                .as_deref()
                .and_then(parse_release_time)
                .map(|date| (f64::from(date.year()) - 2000.0) / 50.0),
            row.redshift,
            row.distance_proxy.map(signed_log1p),
            held(&row.program_id),
            held(&row.instrument),
            Some(finite.count() as f64 / row.features.len().max(1) as f64),
        ]);
    }
    out
}

fn selected_features(row: &data_core::CatalogFeatureRow, feature_mode: FeatureMode) -> &[f64] {
    match feature_mode {
        FeatureMode::Raw => &row.features,
        FeatureMode::Residualized => row
            .residualized_features
            .as_deref()
            .unwrap_or(&row.features),
    }
}

fn algebra_channel_names(
    channels: &[CatalogFeatureChannel],
    feature_mode: FeatureMode,
) -> Vec<String> {
    let mut out = channels
        .iter()
        .take(8)
        .map(|channel| match feature_mode {
            FeatureMode::Raw => channel.name.clone(),
            FeatureMode::Residualized => format!("residualized:{}", channel.name),
        })
        .collect::<Vec<_>>();
    out.extend([
        "ra_deg".to_string(),
        "dec_deg".to_string(),
        "time_year".to_string(),
        "redshift".to_string(),
        "distance_proxy_log1p".to_string(),
        "program_present".to_string(),
        "instrument_present".to_string(),
        "feature_completeness".to_string(),
    ]);
    out
}

fn center_vectors(vectors: &[[f64; ALGEBRA_DIM]]) -> Vec<[f64; ALGEBRA_DIM]> {
    if vectors.is_empty() {
        return Vec::new();
    }
    let mut means = [0.0_f64; ALGEBRA_DIM];
    let mut counts = [0usize; ALGEBRA_DIM];
    for vector in vectors {
        for (idx, value) in vector.iter().enumerate() {
            if value.is_finite() {
                means[idx] += value;
                counts[idx] += 1;
            }
        }
    }
    for idx in 0..ALGEBRA_DIM {
        if counts[idx] > 0 {
            means[idx] /= counts[idx] as f64;
        }
    }
    vectors
        .iter()
        .map(|vector| {
            let mut centered = [0.0_f64; ALGEBRA_DIM];
            for idx in 0..ALGEBRA_DIM {
                centered[idx] = if vector[idx].is_finite() {
                    vector[idx] - means[idx]
                } else {
                    0.0
                };
            }
            centered
        })
        .collect()
}

fn covariance_matrix(vectors: &[[f64; ALGEBRA_DIM]]) -> [[f64; ALGEBRA_DIM]; ALGEBRA_DIM] {
    let mut covariance = [[0.0_f64; ALGEBRA_DIM]; ALGEBRA_DIM];
    if vectors.is_empty() {
        return covariance;
    }
    for vector in vectors {
        for row in 0..ALGEBRA_DIM {
            for col in row..ALGEBRA_DIM {
                let product = vector[row] * vector[col];
                covariance[row][col] += product;
                if row != col {
                    covariance[col][row] += product;
                }
            }
        }
    }
    let n = vectors.len() as f64;
    let mut out = [[0.0_f64; ALGEBRA_DIM]; ALGEBRA_DIM];
    for row in 0..ALGEBRA_DIM {
        for col in 0..ALGEBRA_DIM {
            out[row][col] = covariance[row][col] / n;
        }
    }
    out
}

fn effective_rank(eigenvalues: &[f64]) -> f64 {
    let positive = eigenvalues
        .iter()
        .copied()
        .filter(|value| value.is_finite() && *value > 0.0)
        .collect::<Vec<_>>();
    if positive.is_empty() {
        return 0.0;
    }
    let total = positive.iter().sum::<f64>();
    let entropy = positive
        .iter()
        .map(|value| {
            let p = value / total;
            -p * p.ln()
        })
        .sum::<f64>();
    entropy.exp()
}

fn participation_ratio(eigenvalues: &[f64]) -> f64 {
    let positive = eigenvalues
        .iter()
        .copied()
        .filter(|value| value.is_finite() && *value > 0.0)
        .collect::<Vec<_>>();
    if positive.is_empty() {
        return 0.0;
    }
    let sum = positive.iter().sum::<f64>();
    let sum_sq = positive.iter().map(|value| value * value).sum::<f64>();
    if sum_sq == 0.0 {
        0.0
    } else {
        (sum * sum) / sum_sq
    }
}

fn mean(values: &[f64]) -> f64 {
    let finite = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect::<Vec<_>>();
    if finite.is_empty() {
        return f64::NAN;
    }
    finite.iter().sum::<f64>() / finite.len() as f64
}

fn stddev(values: &[f64], mean_value: f64) -> f64 {
    let finite = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect::<Vec<_>>();
    if finite.is_empty() {
        return f64::NAN;
    }
    let variance = finite
        .iter()
        .map(|value| {
            let delta = *value - mean_value;
            delta * delta
        })
        .sum::<f64>()
        / finite.len() as f64;
    variance.sqrt()
}

fn null_associator_distribution(vectors: &[[f64; ALGEBRA_DIM]], n_perm: usize) -> Vec<f64> {
    if vectors.len() < 3 || n_perm == 0 {
        return Vec::new();
    }
    let mut distribution = Vec::with_capacity(n_perm);
    for perm_idx in 0..n_perm {
        let shuffled = deterministic_column_shuffle(vectors, perm_idx);
        let mut associators = Vec::new();
        for triple in shuffled.windows(3) {
            associators.push(cd_associator_norm(&triple[0], &triple[1], &triple[2]));
        }
        distribution.push(mean(&associators));
    }
    distribution
}

fn deterministic_column_shuffle(
    vectors: &[[f64; ALGEBRA_DIM]],
    perm_idx: usize,
) -> Vec<[f64; ALGEBRA_DIM]> {
    let n = vectors.len();
    let mut shuffled = vec![[0.0_f64; ALGEBRA_DIM]; n];
    for row_idx in 0..n {
        for col_idx in 0..ALGEBRA_DIM {
            let shift = ((perm_idx + 1) * (col_idx + 1)) % n;
            shuffled[row_idx][col_idx] = vectors[(row_idx + shift) % n][col_idx];
        }
    }
    shuffled
}

fn empirical_upper_tail_p_value(observed: f64, null_distribution: &[f64]) -> f64 {
    if null_distribution.is_empty() || !observed.is_finite() {
        return f64::NAN;
    }
    let exceed = null_distribution
        .iter()
        .filter(|value| value.is_finite() && **value >= observed)
        .count();
    (exceed as f64 + 1.0) / (null_distribution.len() as f64 + 1.0)
}

fn load_ultrametric_significance(path: &Path) -> Result<BTreeMap<String, bool>> {
    let mut reader =
        csv::Reader::from_path(path).with_context(|| format!("open {}", path.display()))?;
    let mut out = BTreeMap::new();
    for row in reader.records() {
        let row = row.with_context(|| format!("read {}", path.display()))?;
        let dataset = row.get(0).unwrap_or("").trim();
        let p_value = row.get(6).and_then(|value| value.parse::<f64>().ok());
        if dataset.is_empty() {
            continue;
        }
        out.insert(
            normalize_dataset_key(dataset),
            p_value.map(|value| value <= 0.05).unwrap_or(false),
        );
    }
    Ok(out)
}

fn normalize_dataset_key(value: &str) -> String {
    value
        .split('[')
        .next()
        .unwrap_or(value)
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '_', '/'], "-")
}

fn mean_abs_channels(vectors: &[[f64; ALGEBRA_DIM]]) -> [f64; ALGEBRA_DIM] {
    let mut sums = [0.0_f64; ALGEBRA_DIM];
    let mut counts = [0usize; ALGEBRA_DIM];
    for vector in vectors {
        for (idx, value) in vector.iter().enumerate() {
            if value.is_finite() {
                sums[idx] += value.abs();
                counts[idx] += 1;
            }
        }
    }
    let mut out = [0.0_f64; ALGEBRA_DIM];
    for idx in 0..ALGEBRA_DIM {
        if counts[idx] > 0 {
            out[idx] = sums[idx] / counts[idx] as f64;
        }
    }
    out
}

fn signed_log1p(value: f64) -> f64 {
    value.signum() * value.abs().ln_1p()
}

#[cfg(test)]
mod tests {
    use super::{
        ALGEBRA_DIM, FeatureMode, VectorMode, center_vectors, effective_rank, summarize_dataset,
    };
    use data_core::CatalogFeatureRow;

    #[test]
    fn an_undated_row_changes_no_summary() {
        let row = |id: u8, time_utc: Option<&str>| CatalogFeatureRow {
            cube_name: "test".to_string(),
            dataset: "D".to_string(),
            record_id: id.to_string(),
            modality: "m".to_string(),
            ra_deg: Some(f64::from(id) * 20.0),
            dec_deg: Some(f64::from(id * id)),
            time_utc: time_utc.map(str::to_string),
            redshift: None,
            distance_proxy: None,
            program_id: None,
            instrument: None,
            features: (0..8).map(|k| f64::from((id * (k + 3)) % 11)).collect(),
            residualized_features: None,
        };
        let date = Some("2022-08-09T12:00:00Z");
        let mut rows: Vec<_> = (1..7).map(|id| row(id, date)).collect();
        let summary = |rows: &[CatalogFeatureRow]| {
            summarize_dataset(
                "D".to_string(),
                rows.iter().collect(),
                &vec![String::new(); ALGEBRA_DIM],
                FeatureMode::Raw,
                VectorMode::Default,
                4,
            )
        };
        let dated = summary(&rows);
        rows.push(row(9, None));
        let mixed = summary(&rows);
        assert_eq!((mixed.row_count, mixed.incomplete_row_count), (6, 1));
        assert_eq!(mixed.mean_associator_norm, dated.mean_associator_norm);
        assert_eq!(mixed.null_p_value, dated.null_p_value);
    }

    #[test]
    fn centering_removes_constant_bias() {
        let vectors = vec![[2.0_f64; ALGEBRA_DIM], [4.0_f64; ALGEBRA_DIM]];
        let centered = center_vectors(&vectors);
        assert_eq!(centered[0][0], -1.0);
        assert_eq!(centered[1][0], 1.0);
    }

    #[test]
    fn effective_rank_zero_for_empty_spectrum() {
        assert_eq!(effective_rank(&[]), 0.0);
        assert_eq!(effective_rank(&[0.0, -1.0]), 0.0);
    }
}
