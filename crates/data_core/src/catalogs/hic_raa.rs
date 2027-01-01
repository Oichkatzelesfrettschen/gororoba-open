//! Heavy-ion collision R_AA and v2 data catalogs from HEPData.
//!
//! Provides download URLs, parsing functions, and DatasetProvider
//! implementations for R_AA and v2 measurements needed for the
//! Arleo-Falmagne QGP path-length scaling reproduction.
//!
//! Datasets:
//! - ALICE Pb-Pb 5.02 TeV h+/- R_AA (HEPData record 89396)
//! - CMS Pb-Pb 5.02 TeV h+/- R_AA (INSPIRE ins1496050)
//! - CMS Pb-Pb 2.76 TeV h+/- R_AA (INSPIRE ins1088823)
//! - ATLAS Pb-Pb 5.02 TeV jet R_AA (INSPIRE ins1673184)
//! - CMS Pb-Pb 5.02 TeV v2 (INSPIRE ins1511868)
//! - CMS Pb-Pb 2.76 TeV v2 (INSPIRE ins1107658)
//! - ATLAS Pb-Pb 5.02 TeV jet v2 (INSPIRE ins1967021)
//! - PHENIX Au-Au 200 GeV pi0 R_AA (INSPIRE ins1127262)
//! - ALICE dNch/deta Pb-Pb 5.02 TeV (INSPIRE ins1507090)

use crate::parse::csv_field;
use std::path::Path;

/// Parsed R_AA data point from HEPData CSV.
#[derive(Debug, Clone)]
pub struct RaaPoint {
    /// pT bin low edge (GeV).
    pub pt_lo: f64,
    /// pT bin high edge (GeV).
    pub pt_hi: f64,
    /// pT bin center (GeV).
    pub pt: f64,
    /// R_AA central value.
    pub raa: f64,
    /// Statistical error (symmetric).
    pub stat_err: f64,
    /// Systematic error (positive).
    pub syst_err_up: f64,
    /// Systematic error (negative, stored as positive).
    pub syst_err_down: f64,
}

#[cfg(feature = "fetch")]
pub use super::hic_raa_fetch::HicRaaProvider;

/// Parsed v2 data point from HEPData CSV.
#[derive(Debug, Clone)]
pub struct V2Point {
    /// pT bin low edge (GeV); equal to `pt` in a table of points.
    pub pt_lo: f64,
    /// pT bin high edge (GeV); equal to `pt` in a table of points.
    pub pt_hi: f64,
    /// pT bin center (GeV).
    pub pt: f64,
    /// v2 central value.
    pub v2: f64,
    /// Statistical error.
    pub stat_err: f64,
    /// Systematic error.
    pub syst_err: f64,
}

/// HEPData table descriptor.
#[derive(Debug, Clone)]
pub struct HepDataTable {
    /// Human-readable name.
    pub name: &'static str,
    /// HEPData URL (primary).
    pub url_primary: &'static str,
    /// Fallback URL (alternate INSPIRE/record format).
    pub url_fallback: &'static str,
    /// Local filename within the dataset directory.
    pub filename: &'static str,
}

// ============================================================================
// ALICE Pb-Pb 5.02 TeV h+/- R_AA (HEPData record 89396)
// Already downloaded in Sprint 54B under data/external/alice_pbpb_raa/
// ============================================================================

/// Directory for ALICE Pb-Pb R_AA data.
pub const ALICE_PBPB_RAA_DIR: &str = "alice_pbpb_raa";

/// Number of centrality bins in ALICE data (Tables 1-20).
pub const ALICE_PBPB_RAA_N_CENT: usize = 20;

/// ALICE centrality bin labels matching table order.
pub const ALICE_PBPB_RAA_CENTRALITIES: &[&str] = &[
    "0-5%", "5-10%", "10-15%", "15-20%", "20-25%", "25-30%", "30-35%", "35-40%", "40-45%",
    "45-50%", "50-55%", "55-60%", "60-65%", "65-70%", "70-75%", "75-80%", "80-85%", "85-90%",
    "90-95%", "95-100%",
];

// ============================================================================
// CMS Pb-Pb 5.02 TeV h+/- R_AA (INSPIRE ins1496050)
// ============================================================================

/// CMS 5.02 TeV R_AA HEPData tables (Tables 8-15 = R_AA per centrality).
pub fn cms_pbpb_5020_raa_tables() -> Vec<HepDataTable> {
    (8..=15)
        .map(|t| {
            let cent = match t {
                8 => "0-5%",
                9 => "5-10%",
                10 => "10-30%",
                11 => "30-50%",
                12 => "50-70%",
                13 => "70-90%",
                14 => "0-10%",
                15 => "0-100%",
                _ => "unknown",
            };
            HepDataTable {
                name: Box::leak(format!("CMS PbPb 5.02 TeV R_AA {}", cent).into_boxed_str()),
                url_primary: Box::leak(
                    format!(
                        "https://www.hepdata.net/download/table/ins1496050/Table{}/csv",
                        t
                    )
                    .into_boxed_str(),
                ),
                url_fallback: Box::leak(
                    format!(
                        "https://www.hepdata.net/download/table/ins1496050/Table%20{}/csv",
                        t
                    )
                    .into_boxed_str(),
                ),
                filename: Box::leak(format!("cms_pbpb_5020_raa_table{}.csv", t).into_boxed_str()),
            }
        })
        .collect()
}

/// CMS 5.02 TeV pp reference spectrum (Table 7).
pub fn cms_pp_5020_spectrum_table() -> HepDataTable {
    HepDataTable {
        name: "CMS pp 5.02 TeV reference spectrum",
        url_primary: "https://www.hepdata.net/download/table/ins1496050/Table7/csv",
        url_fallback: "https://www.hepdata.net/download/table/ins1496050/Table%207/csv",
        filename: "cms_pp_5020_spectrum_table7.csv",
    }
}

// ============================================================================
// CMS Pb-Pb 5.02 TeV v2 (INSPIRE ins1511868)
// ============================================================================

/// CMS v2 HEPData tables.
pub fn cms_pbpb_5020_v2_tables() -> Vec<HepDataTable> {
    // Tables vary by centrality; these are the most relevant for the analysis
    (1..=6)
        .map(|t| HepDataTable {
            name: Box::leak(format!("CMS PbPb 5.02 TeV v2 Table{}", t).into_boxed_str()),
            url_primary: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1511868/Table{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            url_fallback: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1511868/Table%20{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            filename: Box::leak(format!("cms_pbpb_5020_v2_table{}.csv", t).into_boxed_str()),
        })
        .collect()
}

// ============================================================================
// ATLAS Pb-Pb 5.02 TeV jet R_AA (INSPIRE ins1673184)
// ============================================================================

/// ATLAS jet R_AA tables (subset: centrality-dependent).
pub fn atlas_jet_raa_tables() -> Vec<HepDataTable> {
    // Tables 1-10 cover different centralities and jet radii
    (1..=10)
        .map(|t| HepDataTable {
            name: Box::leak(format!("ATLAS PbPb 5.02 TeV jet R_AA Table{}", t).into_boxed_str()),
            url_primary: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1673184/Table{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            url_fallback: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1673184/Table%20{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            filename: Box::leak(format!("atlas_jet_raa_table{}.csv", t).into_boxed_str()),
        })
        .collect()
}

// ============================================================================
// ATLAS Pb-Pb 5.02 TeV jet v2 (INSPIRE ins1967021)
// ============================================================================

/// ATLAS jet v2 tables.
pub fn atlas_jet_v2_tables() -> Vec<HepDataTable> {
    (1..=6)
        .map(|t| HepDataTable {
            name: Box::leak(format!("ATLAS PbPb 5.02 TeV jet v2 Table{}", t).into_boxed_str()),
            url_primary: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1967021/Table{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            url_fallback: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1967021/Table%20{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            filename: Box::leak(format!("atlas_jet_v2_table{}.csv", t).into_boxed_str()),
        })
        .collect()
}

// ============================================================================
// PHENIX Au-Au 200 GeV pi0 R_AA (INSPIRE ins1127262)
// ============================================================================

/// PHENIX pi0 R_AA tables.
pub fn phenix_auau_raa_tables() -> Vec<HepDataTable> {
    (1..=8)
        .map(|t| HepDataTable {
            name: Box::leak(format!("PHENIX AuAu 200 GeV pi0 R_AA Table{}", t).into_boxed_str()),
            url_primary: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1127262/Table{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            url_fallback: Box::leak(
                format!(
                    "https://www.hepdata.net/download/table/ins1127262/Table%20{}/csv",
                    t
                )
                .into_boxed_str(),
            ),
            filename: Box::leak(format!("phenix_auau_raa_table{}.csv", t).into_boxed_str()),
        })
        .collect()
}

// ============================================================================
// ALICE Xe-Xe 5.44 TeV h+/- R_AA (HEPData record ins1672790, Table 3)
// PLB 788 (2019) 166-179
// Original HEPData Table 3 contains all centralities in one file.
// Split locally into per-centrality files alice_xexe_raa_table{1..8}.csv.
// Tables 1-8 (local): 0-5%, 5-10%, 10-20%, 20-30%, 30-40%, 40-50%, 50-60%, 60-70%
// ============================================================================

/// Directory for ALICE Xe-Xe R_AA data.
pub const ALICE_XEXE_RAA_DIR: &str = "alice_xexe_raa";

/// ALICE Xe-Xe 5.44 TeV R_AA centrality labels (Tables 1-8).
pub const ALICE_XEXE_RAA_CENTRALITIES: &[&str] = &[
    "0-5%", "5-10%", "10-20%", "20-30%", "30-40%", "40-50%", "50-60%", "60-70%",
];

/// ALICE Xe-Xe 5.44 TeV R_AA HEPData tables.
pub fn alice_xexe_5440_raa_tables() -> Vec<HepDataTable> {
    (1..=8)
        .map(|t| {
            let cent = ALICE_XEXE_RAA_CENTRALITIES[t - 1];
            HepDataTable {
                name: Box::leak(format!("ALICE XeXe 5.44 TeV R_AA {}", cent).into_boxed_str()),
                url_primary: Box::leak(
                    format!(
                        "https://www.hepdata.net/download/table/ins1672790/Table{}/csv",
                        t
                    )
                    .into_boxed_str(),
                ),
                url_fallback: Box::leak(
                    format!(
                        "https://www.hepdata.net/download/table/ins1672790/Table%20{}/csv",
                        t
                    )
                    .into_boxed_str(),
                ),
                filename: Box::leak(format!("alice_xexe_raa_table{}.csv", t).into_boxed_str()),
            }
        })
        .collect()
}

// ============================================================================
// Parsing
// ============================================================================

/// Columns of a HEPData table that lists one quantity against pT.
#[derive(Debug, Clone, Copy)]
struct PtColumns {
    /// Low and high edge of the bin; a table of points has its pT in column 0 alone.
    edges: Option<(usize, usize)>,
    value: usize,
    stat: usize,
    syst_up: usize,
    syst_down: usize,
}

impl PtColumns {
    /// Find the columns by name. HEPData puts the axis first, with its edges where it has bins, then the value and
    /// its errors. The errors are "stat" and "sys"; a table with other error sources states no total and is refused.
    fn named(header: &csv::StringRecord, value_names: &[&str]) -> Result<Self, String> {
        let names: Vec<String> = header.iter().map(str::to_uppercase).collect();
        let missing = |what: &str| format!("no {what} column in {names:?}");
        let is_pt = |name: &str| {
            let letters: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
            letters.starts_with("PT") || letters.starts_with("PRMT")
        };
        if !is_pt(&names[0]) {
            return Err(missing("leading pT"));
        }
        // A ratio of two R_AA holds the name too.
        let value = (1..names.len())
            .find(|&i| value_names.iter().any(|v| names[i].contains(v)) && !names[i].contains('/'))
            .ok_or_else(|| missing(value_names[0]))?;
        let edge = |marks: [&str; 2]| {
            (0..value).find(|&i| is_pt(&names[i]) && marks.iter().any(|m| names[i].contains(m)))
        };
        let errors = |kinds: &[&str]| -> Vec<usize> {
            (value + 1..names.len())
                .take_while(|&i| {
                    ["STAT", "SYS", "NORM"]
                        .iter()
                        .any(|e| names[i].starts_with(e))
                })
                .filter(|&i| kinds.contains(&names[i].trim_end_matches([' ', '+', '-'])))
                .collect()
        };
        let stat = errors(&["STAT"]);
        let syst = errors(&["SYS", "SYST"]);
        Ok(Self {
            edges: edge(["LOW", "PT_LO"]).zip(edge(["HIGH", "PT_HI"])),
            value,
            stat: *stat.first().ok_or_else(|| missing("statistical error"))?,
            syst_up: *syst.first().ok_or_else(|| missing("systematic error"))?,
            syst_down: syst[syst.len() - 1],
        })
    }

    /// The two layouts of a table without a header: 10 columns from the bin center on, or 7 from the low edge on.
    fn by_count(columns: usize) -> Result<Self, String> {
        let first = match columns {
            10 => 1,
            7 => 0,
            _ => return Err(format!("{columns} columns without a header")),
        };
        Ok(Self {
            edges: Some((first, first + 1)),
            value: first + 2,
            stat: first + 3,
            syst_up: first + 5,
            syst_down: first + 6,
        })
    }
}

/// One row of such a table, with the errors as absolute values.
struct PtRow {
    pt_lo: f64,
    pt_hi: f64,
    pt: f64,
    value: f64,
    stat: f64,
    syst_up: f64,
    syst_down: f64,
}

/// Read the rows of a HEPData table. HEPData writes "-" for a bin without a value; each other field is a number.
fn read_pt_table(path: &Path, value_names: &[&str]) -> Result<Vec<PtRow>, String> {
    let fail = |what: String| format!("{}: {what}", path.display());
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .comment(Some(b'#'))
        .trim(csv::Trim::All)
        .from_path(path)
        .map_err(|e| fail(e.to_string()))?;
    let mut columns: Option<PtColumns> = None;
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|e| fail(e.to_string()))?;
        // Lines of text precede the header in some tables.
        if record.len() < 3 || record[0].starts_with('*') {
            continue;
        }
        let layout = match columns {
            Some(layout) => layout,
            None if record[0].parse::<f64>().is_err() => {
                columns = Some(PtColumns::named(&record, value_names).map_err(fail)?);
                continue;
            }
            None => *columns.insert(PtColumns::by_count(record.len()).map_err(fail)?),
        };
        if record.get(layout.value) == Some("-") {
            continue;
        }
        let number = |column: usize| csv_field::<f64>(&record, column).map_err(fail);
        let (pt_lo, pt_hi) = match layout.edges {
            Some((low, high)) => (number(low)?, number(high)?),
            None => (number(0)?, number(0)?),
        };
        rows.push(PtRow {
            pt_lo,
            pt_hi,
            pt: 0.5 * (pt_lo + pt_hi),
            value: number(layout.value)?,
            stat: number(layout.stat)?.abs(),
            syst_up: number(layout.syst_up)?.abs(),
            syst_down: number(layout.syst_down)?.abs(),
        });
    }
    if rows.is_empty() {
        return Err(fail("no data rows".to_string()));
    }
    Ok(rows)
}

/// Parse a HEPData table of R_AA against pT. A table of another quantity is an error.
pub fn parse_raa_csv(path: &Path) -> Result<Vec<RaaPoint>, String> {
    let rows = read_pt_table(
        path,
        &["R_{AA}", "R_AA", "RAA", "NUCLEAR MODIFICATION FACTOR"],
    )?;
    Ok(rows
        .into_iter()
        .map(|row| RaaPoint {
            pt_lo: row.pt_lo,
            pt_hi: row.pt_hi,
            pt: row.pt,
            raa: row.value,
            stat_err: row.stat,
            syst_err_up: row.syst_up,
            syst_err_down: row.syst_down,
        })
        .collect())
}

/// Parse a HEPData table of v2 against pT. A table of another quantity is an error.
pub fn parse_v2_csv(path: &Path) -> Result<Vec<V2Point>, String> {
    let rows = read_pt_table(path, &["V_{2}", "V2"])?;
    Ok(rows
        .into_iter()
        .map(|row| V2Point {
            pt_lo: row.pt_lo,
            pt_hi: row.pt_hi,
            pt: row.pt,
            v2: row.value,
            stat_err: row.stat,
            syst_err: row.syst_up,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cms_raa_table_count() {
        let tables = cms_pbpb_5020_raa_tables();
        assert_eq!(tables.len(), 8, "Expected 8 CMS R_AA tables (Tables 8-15)");
    }

    #[test]
    fn test_cms_v2_table_count() {
        let tables = cms_pbpb_5020_v2_tables();
        assert_eq!(tables.len(), 6, "Expected 6 CMS v2 tables");
    }

    #[test]
    fn test_atlas_jet_raa_table_count() {
        let tables = atlas_jet_raa_tables();
        assert_eq!(tables.len(), 10, "Expected 10 ATLAS jet R_AA tables");
    }

    #[test]
    fn test_url_format() {
        let tables = cms_pbpb_5020_raa_tables();
        for table in &tables {
            assert!(
                table.url_primary.starts_with("https://"),
                "URL should start with https://: {}",
                table.url_primary
            );
            assert!(
                table.url_primary.ends_with("/csv"),
                "URL should end with /csv: {}",
                table.url_primary
            );
        }
    }

    #[test]
    fn test_alice_centrality_count() {
        assert_eq!(ALICE_PBPB_RAA_CENTRALITIES.len(), ALICE_PBPB_RAA_N_CENT);
    }

    #[test]
    fn test_parse_raa_csv_10col_alice_format() {
        // Real ALICE HEPData 10-col format: center, LOW, HIGH, R_{AA}, stat+, stat-, syst+, syst-, norm+, norm-
        let csv = "\
#: table_doi: 10.17182/hepdata.89396.v1/t1
#: name: Table 1
p_{T} (GeV/c),p_{T} (GeV/c) LOW,p_{T} (GeV/c) HIGH,R_{AA},stat +,stat -,syst +,syst -,norm +,norm -
0.175,0.15,0.2,0.185347,4.29029e-05,-4.29029e-05,0.00964405,-0.00964405,0.00759329,-0.00759329
0.225,0.2,0.25,0.194939,3.08507e-05,-3.08507e-05,0.00792924,-0.00792924,0.00798624,-0.00798624
";
        let mut f = tempfile::NamedTempFile::new().unwrap();
        std::io::Write::write_all(&mut f, csv.as_bytes()).unwrap();
        std::io::Write::flush(&mut f).unwrap();

        let pts = parse_raa_csv(f.path()).unwrap();
        assert_eq!(pts.len(), 2, "Should parse 2 data rows");
        // pt_lo should be column 1 (LOW), not column 0 (center)
        assert!(
            (pts[0].pt_lo - 0.15).abs() < 1e-6,
            "pt_lo should be 0.15 (LOW), got {}",
            pts[0].pt_lo
        );
        assert!(
            (pts[0].pt_hi - 0.2).abs() < 1e-6,
            "pt_hi should be 0.2 (HIGH), got {}",
            pts[0].pt_hi
        );
        assert!(
            (pts[0].raa - 0.185347).abs() < 1e-4,
            "raa should be 0.185347, got {}",
            pts[0].raa
        );
        assert!(
            (pts[0].syst_err_up - 0.00964405).abs() < 1e-6,
            "syst_err_up should be 0.00964405, got {}",
            pts[0].syst_err_up
        );
    }

    #[test]
    fn test_parse_raa_csv_simple_7col_format() {
        let csv = "\
pT_lo,pT_hi,R_AA,stat+,stat-,syst+,syst-
5.0,6.0,0.35,0.02,-0.02,0.05,-0.05
6.0,8.0,0.40,0.03,-0.03,0.06,-0.06
";
        let mut f = tempfile::NamedTempFile::new().unwrap();
        std::io::Write::write_all(&mut f, csv.as_bytes()).unwrap();
        std::io::Write::flush(&mut f).unwrap();

        let pts = parse_raa_csv(f.path()).unwrap();
        assert_eq!(pts.len(), 2);
        assert!((pts[0].pt_lo - 5.0).abs() < 1e-6);
        assert!((pts[0].pt_hi - 6.0).abs() < 1e-6);
        assert!((pts[0].raa - 0.35).abs() < 1e-6);
    }

    #[test]
    fn test_parse_raa_csv_no_header_10col() {
        // 10-col with no header: should detect via column count
        let csv = "\
0.175,0.15,0.2,0.185347,4.29029e-05,-4.29029e-05,0.00964405,-0.00964405,0.00759329,-0.00759329
";
        let mut f = tempfile::NamedTempFile::new().unwrap();
        std::io::Write::write_all(&mut f, csv.as_bytes()).unwrap();
        std::io::Write::flush(&mut f).unwrap();

        let pts = parse_raa_csv(f.path()).unwrap();
        assert_eq!(pts.len(), 1);
        assert!(
            (pts[0].pt_lo - 0.15).abs() < 1e-6,
            "10-col without header should map col 1 to pt_lo"
        );
        assert!(
            (pts[0].raa - 0.185347).abs() < 1e-4,
            "10-col without header should map col 3 to raa"
        );
    }

    #[test]
    fn test_parse_raa_csv_real_alice_file() {
        let path = std::path::Path::new("data/external/alice_pbpb_raa/table_1.csv");
        if !path.exists() {
            eprintln!("Skipping: ALICE data not available");
            return;
        }
        let pts = parse_raa_csv(path).unwrap();
        assert!(pts.len() > 10, "Should parse many R_AA points");
        // First point in 0-5% centrality: R_AA should be < 1 (suppression)
        assert!(
            pts[0].raa < 1.0 && pts[0].raa > 0.0,
            "R_AA should be in (0,1), got {}",
            pts[0].raa
        );
        // pt_lo should be small pT values, not R_AA values
        assert!(
            pts[0].pt_lo < 1.0,
            "pt_lo should be < 1 GeV for first bin, got {}",
            pts[0].pt_lo
        );
    }

    #[test]
    fn test_parse_v2_csv_with_header() {
        let csv = "\
pT_lo,pT_hi,v2,stat,syst
1.0,2.0,0.05,0.01,0.005
2.0,3.0,0.08,0.015,0.007
";
        let mut f = tempfile::NamedTempFile::new().unwrap();
        std::io::Write::write_all(&mut f, csv.as_bytes()).unwrap();
        std::io::Write::flush(&mut f).unwrap();

        let pts = parse_v2_csv(f.path()).unwrap();
        assert_eq!(pts.len(), 2);
        assert!((pts[0].v2 - 0.05).abs() < 1e-6);
    }

    fn table(text: &str) -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        std::io::Write::write_all(&mut file, text.as_bytes()).unwrap();
        file
    }

    /// The CMS tables of v2 (INSPIRE ins1511868) list points, not bins.
    #[test]
    fn test_parse_v2_csv_of_points() {
        let file = table(
            "#: name: Table 3\n$p_{T}$ [GEV/C],$v_{2}\\{SP\\}$,stat +,stat -,sys +,sys -\n\
             1.1,0.0945,0.0001,-0.0001,0.0019,-0.0019\n",
        );
        let points = parse_v2_csv(file.path()).unwrap();
        let p = &points[0];
        assert_eq!((p.pt, p.pt_lo, p.pt_hi), (1.1, 1.1, 1.1));
        assert_eq!((p.v2, p.stat_err, p.syst_err), (0.0945, 0.0001, 0.0019));
    }

    /// The edges of another axis are not those of pT.
    #[test]
    fn test_edges_belong_to_pt() {
        let file = table(
            "$p_{\\rm T}$ [GeV/c],centrality,centrality LOW,centrality HIGH,$v_{2}$,stat +,stat -,sys +,sys -\n\
             1.1,5,0,10,0.0945,0.0001,-0.0001,0.0019,-0.0019\n",
        );
        assert_eq!(parse_v2_csv(file.path()).unwrap()[0].pt, 1.1);
    }

    /// ATLAS lists the systematic errors first, and CMS quotes names that hold a comma.
    #[test]
    fn test_errors_are_read_by_name() {
        let file = table(
            "PT [GEV],PT [GEV] LOW,PT [GEV] HIGH,RAA,sys +,sys -,stat +,stat -,\"sys,lumi +\"\n\
             45,40,50,0.5,0.03,-0.04,0.01,-0.01,0.2\n60,50,70,-,0,0,0,0,0\n",
        );
        let points = parse_raa_csv(file.path()).unwrap();
        assert_eq!(points.len(), 1, "a bin without a value gives no point");
        let p = &points[0];
        assert_eq!((p.raa, p.stat_err), (0.5, 0.01));
        assert_eq!((p.syst_err_up, p.syst_err_down), (0.03, 0.04));
    }

    #[test]
    fn test_other_tables_are_errors() {
        for text in [
            "PT LOW,PT HIGH,SIGMA(PT RECO / PT TRUTH),stat +,stat -,sys +\n40,45,0.1,0.01,-0.01,0.1\n",
            "Centrality (%),Centrality (%) LOW,Centrality (%) HIGH,R_{AA},stat +,syst +\n5,0,10,0.3,0.1,0.1\n",
            "pT_lo,pT_hi,R_AA,stat+,stat-,syst+,syst-\n5.0,6.0,0.35,,-0.02,0.05,-0.05\n",
            "5.0,4.0,6.0,0.35,0.02,-0.02,0.05,-0.05\n",
            "PT,PT LOW,PT HIGH,RAA,stat,sys_uncorr,sys_corr\n5.5,5.0,6.0,0.35,0.01,0.03,0.08\n",
            "PT,PT LOW,PT HIGH,RAA,error,RAA (5-10%),stat,sys\n5.5,5.0,6.0,0.15,0.02,0.18,0.005,0.01\n",
            "PT,PT LOW,PT HIGH,R_AA(5.02 TeV)/R_AA(2.76 TeV),stat,sys\n5.5,5.0,6.0,0.9,0.1,0.1\n",
            "PT,RAA,stat,sys\nNaN,0.3,0.1,0.1\n5.5,NaN,0.1,0.1\n",
        ] {
            assert!(parse_raa_csv(table(text).path()).is_err(), "{text}");
        }
    }
}
