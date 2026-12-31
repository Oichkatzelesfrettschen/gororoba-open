use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, Utc};
use clap::Parser;
use data_core::{
    catalogs::{
        hst::{HstPublicObservation, parse_hst_public_metadata_csv},
        jwst::{JwstPublicObservation, parse_jwst_public_metadata_csv},
    },
    filter_count,
    parse::parse_release_time,
};
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "mast-program-clustering",
    about = "Cluster bounded JWST/HST metadata by program, release time, and instrument"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    repo_root: PathBuf,

    #[arg(long)]
    out_csv: Option<PathBuf>,

    #[arg(long)]
    out_report: Option<PathBuf>,
}

#[derive(Debug, Clone)]
struct ProgramObservation {
    mission: String,
    proposal_id: String,
    instrument_name: String,
    target_name: String,
    release_time_utc: String,
    ra_deg: f64,
    dec_deg: f64,
    filters: String,
}

#[derive(Debug, Serialize)]
struct ClusterRow {
    mission: String,
    proposal_id: String,
    instrument_name: String,
    release_year: i32,
    observation_count: usize,
    target_count: usize,
    filter_token_count_mean: f64,
    mean_ra_deg: f64,
    mean_dec_deg: f64,
    release_start_utc: String,
    release_end_utc: String,
}

#[derive(Debug, Serialize)]
struct ClusterReport {
    generated_at_utc: String,
    missions: Vec<String>,
    cluster_count: usize,
    undated_observation_count: usize,
    /// Records without an identifier or a finite sky position.
    unplaced_observation_count: usize,
    source_paths: Vec<String>,
    notes: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let date = Utc::now().date_naive();
    let out_csv = cli.out_csv.unwrap_or_else(|| {
        PathBuf::from("reports").join(format!("mast_program_clustering_{}.csv", date))
    });
    let out_report = cli.out_report.unwrap_or_else(|| {
        PathBuf::from("reports").join(format!("mast_program_clustering_{}.toml", date))
    });

    let jwst_path = cli
        .repo_root
        .join("data/external/jwst_public_observations.csv");
    let hst_path = cli
        .repo_root
        .join("data/external/hst_public_observations.csv");
    let mut source_paths = Vec::new();
    let mut observations = Vec::new();
    let mut record_count = 0;

    if jwst_path.exists() {
        source_paths.push(jwst_path.display().to_string());
        observations.extend(
            parse_jwst_public_metadata_csv(&jwst_path)?
                .into_iter()
                .inspect(|_| record_count += 1)
                .filter_map(program_observation_from_jwst),
        );
    }
    if hst_path.exists() {
        source_paths.push(hst_path.display().to_string());
        observations.extend(
            parse_hst_public_metadata_csv(&hst_path)?
                .into_iter()
                .inspect(|_| record_count += 1)
                .filter_map(program_observation_from_hst),
        );
    }

    let clusters = cluster_programs(&observations);
    if let Some(parent) = out_csv.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Some(parent) = out_report.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut writer = csv::Writer::from_path(&out_csv)?;
    for row in &clusters {
        writer.serialize(row)?;
    }
    writer.flush()?;

    let mut missions = clusters
        .iter()
        .map(|row| row.mission.clone())
        .collect::<Vec<_>>();
    missions.sort();
    missions.dedup();
    let report = ClusterReport {
        generated_at_utc: Utc::now().to_rfc3339(),
        missions,
        cluster_count: clusters.len(),
        undated_observation_count: observations.len()
            - clusters.iter().map(|row| row.observation_count).sum::<usize>(),
        unplaced_observation_count: record_count - observations.len(),
        source_paths,
        notes: vec![
            "Clusters are keyed by mission + proposal_id + instrument_name + release_year.".to_string(),
            "This is a bounded program/time clustering lane over public MAST metadata, not a full archive workflow."
                .to_string(),
        ],
    };
    fs::write(&out_report, toml::to_string_pretty(&report)?)
        .with_context(|| format!("write {}", out_report.display()))?;
    println!("clusters = {}", clusters.len());
    println!("csv = {}", out_csv.display());
    println!("report = {}", out_report.display());
    Ok(())
}

fn cluster_programs(observations: &[ProgramObservation]) -> Vec<ClusterRow> {
    let mut groups: BTreeMap<(String, String, String, i32), Vec<&ProgramObservation>> =
        BTreeMap::new();
    for observation in observations {
        // The archives give a planned observation no release date; it belongs to no release year.
        let Some(release_year) =
            parse_release_time(&observation.release_time_utc).map(|date| date.year())
        else {
            continue;
        };
        groups
            .entry((
                observation.mission.clone(),
                observation.proposal_id.clone(),
                observation.instrument_name.clone(),
                release_year,
            ))
            .or_default()
            .push(observation);
    }

    groups
        .into_iter()
        .map(
            |((mission, proposal_id, instrument_name, release_year), group)| {
                let observation_count = group.len();
                let mut targets = group
                    .iter()
                    .map(|row| row.target_name.clone())
                    .collect::<Vec<_>>();
                targets.sort();
                targets.dedup();
                let filter_token_count_mean = group
                    .iter()
                    .map(|row| filter_count(&row.filters))
                    .sum::<f64>()
                    / observation_count as f64;
                let mean_ra_deg =
                    group.iter().map(|row| row.ra_deg).sum::<f64>() / observation_count as f64;
                let mean_dec_deg =
                    group.iter().map(|row| row.dec_deg).sum::<f64>() / observation_count as f64;
                let mut release_times = group
                    .iter()
                    .filter_map(|row| parse_release_time(&row.release_time_utc))
                    .collect::<Vec<_>>();
                release_times.sort();
                let release_start_utc = release_times
                    .first()
                    .map(DateTime::<Utc>::to_rfc3339)
                    .unwrap_or_default();
                let release_end_utc = release_times
                    .last()
                    .map(DateTime::<Utc>::to_rfc3339)
                    .unwrap_or_default();
                ClusterRow {
                    mission,
                    proposal_id,
                    instrument_name,
                    release_year,
                    observation_count,
                    target_count: targets.len(),
                    filter_token_count_mean,
                    mean_ra_deg,
                    mean_dec_deg,
                    release_start_utc,
                    release_end_utc,
                }
            },
        )
        .collect()
}

fn program_observation_from_jwst(row: JwstPublicObservation) -> Option<ProgramObservation> {
    if !row.s_ra.is_finite() || !row.s_dec.is_finite() || row.obsid.trim().is_empty() {
        return None;
    }
    Some(ProgramObservation {
        mission: "JWST".to_string(),
        proposal_id: row.proposal_id,
        instrument_name: row.instrument_name,
        target_name: row.target_name,
        release_time_utc: row.t_obs_release,
        ra_deg: row.s_ra,
        dec_deg: row.s_dec,
        filters: row.filters,
    })
}

fn program_observation_from_hst(row: HstPublicObservation) -> Option<ProgramObservation> {
    if !row.s_ra.is_finite() || !row.s_dec.is_finite() || row.obsid.trim().is_empty() {
        return None;
    }
    Some(ProgramObservation {
        mission: "HST".to_string(),
        proposal_id: row.proposal_id,
        instrument_name: row.instrument_name,
        target_name: row.target_name,
        release_time_utc: row.t_obs_release,
        ra_deg: row.s_ra,
        dec_deg: row.s_dec,
        filters: row.filters,
    })
}

#[cfg(test)]
mod tests {
    use super::{ProgramObservation, cluster_programs};

    #[test]
    fn an_observation_without_a_release_date_joins_no_cluster() {
        let observations: Vec<ProgramObservation> = ["59800.5", "", "2022-08-09T12:00:00", "TBD"]
            .iter()
            .map(|date| ProgramObservation {
                mission: "JWST".to_string(),
                proposal_id: "1".to_string(),
                instrument_name: "CAM".to_string(),
                target_name: "T".to_string(),
                release_time_utc: date.to_string(),
                ra_deg: 1.0,
                dec_deg: 2.0,
                filters: "A;B".to_string(),
            })
            .collect();
        let clusters = cluster_programs(&observations);
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0].release_year, 2022);
        assert_eq!(clusters[0].observation_count, 2);
        assert_eq!(clusters[0].filter_token_count_mean, 2.0);
    }
}
