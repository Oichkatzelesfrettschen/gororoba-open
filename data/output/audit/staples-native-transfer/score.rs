// SPDX-License-Identifier: MIT
use anyhow::{Result, ensure};
use gororoba_cli_physics::staple_logistic::weighted_auc;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

#[derive(Deserialize)]
struct Fit {
    name: String,
    columns: Vec<usize>,
    mean: Vec<f64>,
    std: Vec<f64>,
    beta: Vec<f64>,
}

fn main() -> Result<()> {
    let fits: Vec<Fit> = serde_json::from_slice(&fs::read("frozen.json")?)?;
    ensure!(fits.len() == 9);
    for fit in &fits {
        let n = fit.columns.len();
        ensure!(n == fit.mean.len() && n == fit.std.len() && n + 1 == fit.beta.len());
        ensure!(
            fit.columns.iter().all(|k| (3..37).contains(k))
                && fit.std.iter().all(|v| v.is_finite() && *v > 0.0)
        );
    }
    for probe in ["d", "e"] {
        let data = fs::read(format!("{probe}.bin"))?;
        ensure!(data.len() % (37 * 4) == 0);
        let values: Vec<f32> = data
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        drop(data);
        ensure!(
            values
                .chunks_exact(37)
                .all(|x| x.iter().all(|v| v.is_finite())
                    && matches!(x[0], 2015.0 | 2016.0)
                    && matches!(x[2], 0.0 | 1.0))
        );
        for year in [2015, 2016] {
            let rows: Vec<_> = values
                .chunks_exact(37)
                .filter(|r| r[0] == year as f32)
                .collect();
            let count = |positive: bool| {
                rows.iter()
                    .filter(|r| !positive || r[2] == 1.0)
                    .map(|r| r[1] as u16)
                    .collect::<BTreeSet<_>>()
                    .len()
            };
            ensure!(count(false) >= 30 && count(true) >= 10);
            let labels: Vec<_> = rows.iter().map(|x| x[2] as u8).collect();
            let weights = vec![1.0; rows.len()];
            let mut auc = BTreeMap::new();
            for fit in &fits {
                let score: Vec<f64> = rows
                    .iter()
                    .map(|r| {
                        fit.columns
                            .iter()
                            .enumerate()
                            .fold(fit.beta[0], |a, (j, &k)| {
                                a + fit.beta[j + 1] * (f64::from(r[k]) - fit.mean[j]) / fit.std[j]
                            })
                    })
                    .collect();
                ensure!(score.iter().all(|v| v.is_finite()));
                let mut ranked: Vec<_> = score.into_iter().zip(labels.iter().copied()).collect();
                ranked.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
                let (scores, sorted_labels): (Vec<_>, Vec<_>) = ranked.into_iter().unzip();
                let value = weighted_auc(&scores, &sorted_labels, &weights);
                ensure!(value.is_finite() && auc.insert(&fit.name, value).is_none());
            }
            println!(
                "{}",
                serde_json::json!({"probe":probe,"year":year,"auc":auc})
            );
        }
    }
    Ok(())
}
