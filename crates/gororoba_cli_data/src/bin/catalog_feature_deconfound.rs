use anyhow::{Context, Result, bail};
use chrono::{Datelike, Utc};
use clap::Parser;
use data_core::{
    CatalogFeatureCube, CatalogNuisanceModel, NuisanceEffectReport, ResidualizedCatalogFeatureCube,
    complete_rows, parse::parse_release_time, parse_catalog_feature_cube_json,
};
use serde::Serialize;
use stats_core::helpers::ridge_predictions;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

#[derive(Parser, Debug)]
#[command(
    name = "catalog-feature-deconfound",
    about = "Residualize generic catalog feature cubes against dataset-specific nuisance metadata"
)]
struct Cli {
    #[arg(long)]
    cube_json: PathBuf,

    #[arg(long, default_value_t = 1.0)]
    ridge_lambda: f64,

    #[arg(long)]
    out_json: Option<PathBuf>,

    #[arg(long)]
    out_report: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
struct Report {
    generated_at_utc: String,
    cube_json: String,
    output_json: String,
    dataset_count: usize,
    nuisance_models: Vec<CatalogNuisanceModel>,
    nuisance_reports: Vec<NuisanceEffectReport>,
}

#[derive(Debug, Clone)]
struct Encoders {
    program_codes: BTreeMap<String, usize>,
    instrument_codes: BTreeMap<String, usize>,
    modality_codes: BTreeMap<String, usize>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let out_json = cli.out_json.unwrap_or_else(|| {
        PathBuf::from("reports").join(format!(
            "catalog_feature_cube_deconfounded_{}.json",
            Utc::now().date_naive()
        ))
    });
    let out_report = cli.out_report.unwrap_or_else(|| {
        PathBuf::from("reports").join(format!(
            "catalog_feature_deconfound_{}.toml",
            Utc::now().date_naive()
        ))
    });

    let mut cube: CatalogFeatureCube = parse_catalog_feature_cube_json(
        &fs::read(&cli.cube_json).with_context(|| format!("read {}", cli.cube_json.display()))?,
    )
    .with_context(|| format!("parse {}", cli.cube_json.display()))?;
    let (models, reports) = residualize_cube(&mut cube, cli.ridge_lambda)?;
    cube.manifest.notes.push(
        "Residualized features remove dataset-specific nuisance structure; a row without a nuisance term keeps undefined residuals."
            .to_string(),
    );

    if let Some(parent) = out_json.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Some(parent) = out_report.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(&out_json, serde_json::to_vec_pretty(&cube)?)
        .with_context(|| format!("write {}", out_json.display()))?;
    let wrapped = ResidualizedCatalogFeatureCube {
        cube,
        nuisance_models: models.clone(),
        nuisance_reports: reports.clone(),
    };
    let report = Report {
        generated_at_utc: Utc::now().to_rfc3339(),
        cube_json: cli.cube_json.display().to_string(),
        output_json: out_json.display().to_string(),
        dataset_count: wrapped.cube.manifest.dataset_names.len(),
        nuisance_models: models,
        nuisance_reports: reports,
    };
    fs::write(&out_report, toml::to_string_pretty(&report)?)
        .with_context(|| format!("write {}", out_report.display()))?;

    println!("datasets = {}", report.dataset_count);
    println!("json = {}", out_json.display());
    println!("report = {}", out_report.display());
    Ok(())
}

fn residualize_cube(
    cube: &mut CatalogFeatureCube,
    ridge_lambda: f64,
) -> Result<(Vec<CatalogNuisanceModel>, Vec<NuisanceEffectReport>)> {
    let mut grouped: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, row) in cube.rows.iter().enumerate() {
        grouped.entry(row.dataset.clone()).or_default().push(idx);
    }
    let mut models = Vec::new();
    let mut reports = Vec::new();
    for (dataset, indices) in grouped {
        if indices.is_empty() {
            continue;
        }
        let nuisance_terms = nuisance_terms(&dataset);
        let nuisance = |members: &[usize]| {
            let encoders = build_encoders(cube, members);
            members
                .iter()
                .map(|idx| nuisance_vector(&cube.rows[*idx], &dataset, &encoders))
                .collect::<Vec<_>>()
        };
        let (kept, _) = complete_rows(&nuisance(&indices));
        // A code is a rank among the names, so the names of an incomplete row must not enter it.
        let complete: Vec<usize> = kept.iter().map(|local_idx| indices[*local_idx]).collect();
        let (_, design_rows) = complete_rows(&nuisance(&complete));
        let col_count = cube.rows[indices[0]].features.len();
        for idx in &indices {
            cube.rows[*idx].residualized_features = Some(vec![f64::NAN; col_count]);
        }
        let incomplete_row_count = indices.len() - complete.len();
        let indices = complete;
        let k = design_rows.first().map(Vec::len).unwrap_or(0);
        if k == 0 {
            bail!("nuisance design matrix for {dataset} is empty");
        }
        let mut feature_r2 = vec![0.0; col_count];
        let mut removed_energy = 0.0;
        let mut retained_energy = 0.0;
        let mut valid_columns = 0usize;
        for feature_idx in 0..col_count {
            let valid_positions = indices
                .iter()
                .enumerate()
                .filter_map(|(local_idx, global_idx)| {
                    let value = cube.rows[*global_idx].features[feature_idx];
                    value.is_finite().then_some((local_idx, value))
                })
                .collect::<Vec<_>>();
            if valid_positions.len() < 4 {
                for global_idx in &indices {
                    let row = &mut cube.rows[*global_idx];
                    let slot = row
                        .residualized_features
                        .get_or_insert_with(|| vec![f64::NAN; col_count]);
                    slot[feature_idx] = row.features[feature_idx];
                }
                continue;
            }

            let design_valid: Vec<Vec<f64>> = valid_positions
                .iter()
                .map(|(local_idx, _)| design_rows[*local_idx].clone())
                .collect();
            let y_valid: Vec<f64> = valid_positions.iter().map(|(_, value)| *value).collect();
            let Some(predictions) = ridge_predictions(&design_valid, &y_valid, ridge_lambda) else {
                bail!("ridge solve failed for {dataset} feature {feature_idx}");
            };
            let mean_y = y_valid.iter().sum::<f64>() / y_valid.len() as f64;
            let mut sse = 0.0;
            let mut sst = 0.0;
            for ((local_idx, observed), predicted) in valid_positions.iter().zip(predictions.iter())
            {
                let residual = *observed - *predicted;
                sse += residual * residual;
                let centered = *observed - mean_y;
                sst += centered * centered;
                let global_idx = indices[*local_idx];
                let row = &mut cube.rows[global_idx];
                let slot = row
                    .residualized_features
                    .get_or_insert_with(|| vec![f64::NAN; col_count]);
                slot[feature_idx] = residual;
                removed_energy += *predicted * *predicted;
                retained_energy += residual * residual;
            }
            feature_r2[feature_idx] = if sst > 0.0 {
                (1.0 - sse / sst).clamp(0.0, 1.0)
            } else {
                0.0
            };
            valid_columns += valid_positions.len();
        }

        models.push(CatalogNuisanceModel {
            dataset: dataset.clone(),
            nuisance_terms,
            ridge_lambda,
            notes: dataset_notes(&dataset),
        });
        reports.push(NuisanceEffectReport {
            dataset,
            row_count: indices.len(),
            incomplete_row_count,
            nuisance_term_count: k,
            feature_r2,
            mean_removed_energy: if valid_columns == 0 {
                0.0
            } else {
                removed_energy / valid_columns as f64
            },
            mean_retained_energy: if valid_columns == 0 {
                0.0
            } else {
                retained_energy / valid_columns as f64
            },
        });
    }
    Ok((models, reports))
}

fn build_encoders(cube: &CatalogFeatureCube, indices: &[usize]) -> Encoders {
    Encoders {
        program_codes: stable_codes(indices.iter().filter_map(|idx| {
            cube.rows[*idx]
                .program_id
                .as_ref()
                .filter(|value| !value.trim().is_empty())
                .cloned()
        })),
        instrument_codes: stable_codes(indices.iter().filter_map(|idx| {
            cube.rows[*idx]
                .instrument
                .as_ref()
                .filter(|value| !value.trim().is_empty())
                .cloned()
        })),
        modality_codes: stable_codes(indices.iter().map(|idx| cube.rows[*idx].modality.clone())),
    }
}

fn stable_codes<I>(values: I) -> BTreeMap<String, usize>
where
    I: IntoIterator<Item = String>,
{
    values
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(idx, value)| (value, idx))
        .collect()
}

fn nuisance_terms(dataset: &str) -> Vec<String> {
    match dataset {
        "JWST Public Metadata" | "HST Public Metadata" => vec![
            "intercept".to_string(),
            "release_year".to_string(),
            "program_numeric".to_string(),
            "program_code".to_string(),
            "instrument_code".to_string(),
            "calib_level_code".to_string(),
            "sky_ra_cell".to_string(),
            "sky_dec_cell".to_string(),
            "modality_code".to_string(),
            "feature_completeness".to_string(),
        ],
        "Gaia DR3 Nearby" => vec![
            "intercept".to_string(),
            "g_mag".to_string(),
            "distance_proxy_log1p".to_string(),
            "sky_ra_cell".to_string(),
            "sky_dec_cell".to_string(),
            "feature_completeness".to_string(),
        ],
        _ => vec![
            "intercept".to_string(),
            "redshift_or_distance".to_string(),
            "sky_ra_cell".to_string(),
            "sky_dec_cell".to_string(),
            "modality_code".to_string(),
            "feature_completeness".to_string(),
        ],
    }
}

fn dataset_notes(dataset: &str) -> Vec<String> {
    match dataset {
        "JWST Public Metadata" | "HST Public Metadata" => vec![
            "MAST program/instrument/release structure is treated as nuisance archive organization."
                .to_string(),
        ],
        "Gaia DR3 Nearby" => vec![
            "Magnitude and sky-cell structure are treated as nuisance completeness proxies."
                .to_string(),
        ],
        _ => vec![
            "Residualization uses lightweight nuisance proxies because the bounded lane does not yet expose a full selection-function model."
                .to_string(),
        ],
    }
}

fn nuisance_vector(
    row: &data_core::CatalogFeatureRow,
    dataset: &str,
    encoders: &Encoders,
) -> Vec<Option<f64>> {
    let release_year = row
        .time_utc
        .as_deref()
        .and_then(parse_release_time)
        .map(|time| time.year() as f64);
    let sky_ra_cell = row.ra_deg.map(|value| (value / 15.0).floor());
    let sky_dec_cell = row.dec_deg.map(|value| ((value + 90.0) / 15.0).floor());
    let feature_completeness = row
        .features
        .iter()
        .filter(|value| value.is_finite())
        .count() as f64
        / row.features.len().max(1) as f64;
    match dataset {
        "JWST Public Metadata" | "HST Public Metadata" => vec![
            Some(1.0),
            release_year,
            row.program_id
                .as_deref()
                .and_then(|value| value.parse::<f64>().ok()),
            code(&encoders.program_codes, row.program_id.as_deref()),
            code(&encoders.instrument_codes, row.instrument.as_deref()),
            row.features.get(7).copied(),
            sky_ra_cell,
            sky_dec_cell,
            code(&encoders.modality_codes, Some(&row.modality)),
            Some(feature_completeness),
        ],
        "Gaia DR3 Nearby" => vec![
            Some(1.0),
            row.features.get(4).copied(),
            row.distance_proxy.map(signed_log1p),
            sky_ra_cell,
            sky_dec_cell,
            Some(feature_completeness),
        ],
        _ => vec![
            Some(1.0),
            row.redshift.or(row.distance_proxy).map(signed_log1p),
            sky_ra_cell,
            sky_dec_cell,
            code(&encoders.modality_codes, Some(&row.modality)),
            Some(feature_completeness),
        ],
    }
}

fn code(codes: &BTreeMap<String, usize>, value: Option<&str>) -> Option<f64> {
    codes.get(value?).map(|entry| *entry as f64)
}

fn signed_log1p(value: f64) -> f64 {
    if value.is_sign_negative() {
        -(-value).ln_1p()
    } else {
        value.ln_1p()
    }
}

#[cfg(test)]
mod tests {
    use super::residualize_cube;
    use data_core::{CatalogFeatureCube, CatalogFeatureCubeManifest, CatalogFeatureRow};

    fn row(id: usize, time_utc: Option<&str>) -> CatalogFeatureRow {
        CatalogFeatureRow {
            cube_name: "test".to_string(),
            dataset: "JWST Public Metadata".to_string(),
            record_id: id.to_string(),
            modality: "sky_point_metadata".to_string(),
            ra_deg: Some(15.0 * id as f64),
            dec_deg: Some(1.0),
            time_utc: time_utc.map(str::to_string),
            redshift: None,
            distance_proxy: None,
            program_id: Some((id % 3 + 1).to_string()),
            instrument: Some("CAM".to_string()),
            features: vec![id as f64, 1.0, 7.0, 3.0, 1.0, 1.0, 0.0, 0.0],
            residualized_features: None,
        }
    }

    fn cube(rows: Vec<CatalogFeatureRow>) -> CatalogFeatureCube {
        CatalogFeatureCube {
            manifest: CatalogFeatureCubeManifest {
                cube_name: "test".to_string(),
                generated_at_utc: String::new(),
                row_count: rows.len(),
                dataset_names: vec!["JWST Public Metadata".to_string()],
                source_paths: Vec::new(),
                notes: Vec::new(),
                channels: Vec::new(),
            },
            rows,
        }
    }

    #[test]
    fn an_undated_row_shapes_no_residual_and_has_none() {
        let date = Some("2022-08-09T12:00:00Z");
        let dated: Vec<_> = (0..8).map(|id| row(id, date)).collect();
        let mut with_undated = dated.clone();
        let mut undated = row(500, None);
        undated.program_id = Some("0".to_string());
        undated.instrument = Some("A".to_string());
        with_undated.push(undated);
        let (mut plain, mut mixed) = (cube(dated), cube(with_undated));
        residualize_cube(&mut plain, 1.0).expect("dated rows");
        let (_, reports) = residualize_cube(&mut mixed, 1.0).expect("mixed rows");
        assert_eq!(
            (reports[0].row_count, reports[0].incomplete_row_count),
            (8, 1)
        );
        let undated = mixed.rows.pop().expect("undated row");
        let residuals = undated.residualized_features.expect("slot");
        assert!(residuals.iter().all(|value| value.is_nan()));
        for (left, right) in plain.rows.iter().zip(&mixed.rows) {
            assert_eq!(left.residualized_features, right.residualized_features);
        }
    }
}
