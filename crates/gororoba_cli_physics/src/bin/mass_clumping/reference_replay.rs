// SPDX-License-Identifier: MIT

use anyhow::{Context, Result};
use pyo3::{prelude::*, types::PyModule};
use std::{
    ffi::CString,
    io::{self, Write},
    path::Path,
};

const REPLAY_SOURCE: &str =
    include_str!("../../../../../data/output/audit/dip-statistic-replay/replay.py.txt");

pub(super) fn run(root: &Path) -> Result<()> {
    let source = CString::new(REPLAY_SOURCE).context("reference source contains a null byte")?;
    let report = Python::attach(|python| -> PyResult<String> {
        PyModule::from_code(
            python,
            &source,
            c"dip_reference_replay.py",
            c"dip_reference_replay",
        )?
        .getattr("replay")?
        .call1((root,))?
        .extract()
    })
    .context("run the diptest reference with the selected Python interpreter")?;
    writeln!(io::stdout().lock(), "{report}")?;
    Ok(())
}
