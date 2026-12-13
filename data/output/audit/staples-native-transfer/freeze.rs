// SPDX-License-Identifier: MIT
use anyhow::{Result, ensure};
use gororoba_cli_physics::staple_logistic::fit_irls;
use rayon::prelude::*;
use serde_json::json;
fn standardize(
    wide: &[f32],
    stride: usize,
    rows: &[u32],
    columns: &[usize],
) -> Result<(Vec<f64>, Vec<f64>)> {
    ensure!(!rows.is_empty(), "empty training rows");
    let width = columns.len();
    let sum = rows
        .par_chunks(65536)
        .map(|chunk| {
            let mut result = vec![0.0; width];
            for &row in chunk {
                for (slot, &column) in result.iter_mut().zip(columns) {
                    *slot += f64::from(wide[row as usize * stride + column]);
                }
            }
            result
        })
        .reduce(
            || vec![0.0; width],
            |mut left, right| {
                left.iter_mut().zip(&right).for_each(|(a, b)| *a += b);
                left
            },
        );
    let mean: Vec<f64> = sum.iter().map(|value| value / rows.len() as f64).collect();
    let squares = rows
        .par_chunks(65536)
        .map(|chunk| {
            let mut result = vec![0.0; width];
            for &row in chunk {
                for ((slot, &column), center) in result.iter_mut().zip(columns).zip(&mean) {
                    let delta = f64::from(wide[row as usize * stride + column]) - center;
                    *slot += delta * delta;
                }
            }
            result
        })
        .reduce(
            || vec![0.0; width],
            |mut left, right| {
                left.iter_mut().zip(&right).for_each(|(a, b)| *a += b);
                left
            },
        );
    let scale: Vec<f64> = squares
        .iter()
        .map(|value| (value / rows.len() as f64).sqrt())
        .collect();
    ensure!(
        mean.iter().all(|value| value.is_finite())
            && scale.iter().all(|value| value.is_finite() && *value > 0.0),
        "nonfinite or zero training scale"
    );
    Ok((mean, scale))
}

fn main() -> Result<()> {
    let bytes = std::fs::read("a.bin")?;
    ensure!(bytes.len() % (37 * 4) == 0);
    let v: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|x| f32::from_le_bytes(x.try_into().unwrap()))
        .collect();
    drop(bytes);
    let labels: Vec<_> = v.chunks_exact(37).map(|x| x[2] as u8).collect();
    let rows: Vec<u32> = (0..labels.len() as u32).collect();
    ensure!(
        v.chunks_exact(37)
            .all(|x| (2007.0..=2012.0).contains(&x[0]) && x.iter().all(|t| t.is_finite()))
    );
    let models = [
        ("B", vec![]),
        ("B+A", vec![9]),
        ("B+Cp", vec![11]),
        ("B+C2", vec![12]),
        ("B+Cp+A", vec![11, 9]),
        ("B+S+Cp+C2", (11..37).collect()),
        ("B+S+Cp+C2+A", (11..37).chain([9]).collect()),
        ("B+C2+R", vec![12, 10]),
        ("B+S+Cp+C2+R", (11..37).chain([10]).collect()),
    ];
    let fit: Result<Vec<_>> = models.par_iter().map(|(name,extra)| -> Result<_> {
 let cols:Vec<_>=(3..9).chain(extra.iter().copied()).collect();
 let (mu,sd)=standardize(&v,37,&rows,&cols)?;
 let fit=fit_irls(&v,37,&cols,&rows,&labels,&mu,&sd,1e-6)?;
 ensure!(fit.converged&&fit.beta.iter().all(|x|x.is_finite()));
 eprintln!("{name} converged {}",fit.iterations);
 Ok(json!({"name":name,"columns":cols,"mean":mu,"std":sd,"beta":fit.beta,"iterations":fit.iterations,"rows":rows.len()}))
 }).collect();
    use std::io::Write;
    std::fs::File::create_new("frozen.json")?.write_all(&serde_json::to_vec_pretty(&fit?)?)?;
    Ok(())
}
