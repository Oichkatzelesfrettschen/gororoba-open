// SPDX-License-Identifier: MIT
use anyhow::{Result, ensure};
use std::{io::Write, path::Path};
#[path = "../../../../crates/gororoba_cli_physics/src/bin/staples_causal_validation/admission.rs"]
mod admission;
mod features;
struct Config {
    widths: [usize; 3],
    maximum_gap_seconds: i64,
    maximum_feature_span_seconds: i64,
    label_radius_seconds: i64,
    log_epsilon: f64,
    fill_value: f64,
    threads: usize,
}
mod evidence {
    use sha2::{Digest, Sha256};
    pub fn hex(x: &[u8]) -> String {
        x.iter().map(|v| format!("{v:02x}")).collect()
    }
    pub fn digest(x: &[u8]) -> String {
        hex(&Sha256::digest(x))
    }
    pub fn preserve_bytes(p: &std::path::Path, x: &[u8]) -> anyhow::Result<()> {
        use std::io::Write;
        std::fs::File::create_new(p)?.write_all(x)?;
        Ok(())
    }
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 5,
        "usage: transfer ROOT PROBE FILE_MAP CATALOG"
    );
    let root = Path::new(&args[1]).canonicalize()?;
    let probe = args[2].as_str();
    ensure!(matches!(probe, "a" | "d" | "e"));
    let files = admission::file_map(Path::new(&args[3]))?;
    for (_, path) in &files {
        ensure!(root.join(path).canonicalize()?.starts_with(&root));
    }
    let cfg = Config {
        widths: [64, 256, 1024],
        maximum_gap_seconds: 30,
        maximum_feature_span_seconds: 30,
        label_radius_seconds: 120,
        log_epsilon: 1e-12,
        fill_value: -1e30,
        threads: 6,
    };
    let crossings = admission::catalog(
        Path::new(&args[4]),
        probe,
        "807b79b73b1266981d24c20627d8f85bca585475d07260d4162277a22ce660b5",
    )?;
    std::fs::create_dir(probe)?;
    let set = admission::prepare(
        &root,
        Path::new(probe),
        &files,
        probe,
        &cfg,
        &crossings,
        &features::Ensemble::new()?,
    )?;
    std::fs::File::create_new(format!("{probe}.json"))?
        .write_all(&serde_json::to_vec(&set.files)?)?;
    let mut out = std::io::BufWriter::new(std::fs::File::create_new(format!("{probe}.bin"))?);
    for row in set.rows {
        let f = row.features;
        let g = f.geometry;
        ensure!(f.geometric_capacity[1].is_finite());
        for x in [
            row.year as f32,
            row.file as f32,
            row.label as f32,
            g[0],
            g[1],
            g[2],
            g[3],
            f.pvi[1],
            g[4],
        ]
        .into_iter()
        .chain(f.tensors)
        .chain(f.extra)
        {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    out.flush()?;
    Ok(())
}
