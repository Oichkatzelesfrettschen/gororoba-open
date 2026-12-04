use crate::effective_medium::tmm_reflection;
use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PathionToyLayer {
    pub layer_id: usize,
    pub pathion_indices: String,
    pub diag_abs_mean: String,
    pub n_real: String,
    pub n_imag: String,
    pub thickness_nm: String,
    /// Single-interface power transmittance `1 - ((n - 1) / (n + 1))^2` of the
    /// lossless index `n_real`. The value ignores `n_imag`, the thickness and
    /// the layer count, so it is not a stack absorptance; the retained CSV and
    /// its registry digest bind this header, which fixes the name.
    /// `c053_stack_response` computes the transfer-matrix response of the stack.
    pub tmm_absorptance: String,
    pub degeneracy_note: String,
}

/// Reflectance, transmittance and absorptance of a layer stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackResponse {
    pub reflectance: f64,
    pub transmittance: f64,
    /// `1 - reflectance - transmittance`.
    pub absorptance: f64,
}

pub fn build_pathion_diagonal(dim: usize) -> Result<Vec<f64>, String> {
    if dim != 32 {
        return Err("C-053 toy mapping is fixed to dim=32".to_string());
    }
    Ok((0..dim)
        .map(|idx| if idx % 2 == 0 { 1.0 } else { -1.0 })
        .collect())
}

pub fn diagonal_to_layers(
    diagonal: &[f64],
    group_size: usize,
) -> Result<Vec<PathionToyLayer>, String> {
    if group_size == 0 {
        return Err("group_size must be positive".to_string());
    }
    if !diagonal.len().is_multiple_of(group_size) {
        return Err("diagonal length must be divisible by group_size".to_string());
    }

    let mut layers = Vec::new();
    for layer_id in 0..(diagonal.len() / group_size) {
        let start = layer_id * group_size;
        let stop = start + group_size;
        let block = &diagonal[start..stop];
        let magnitude = block.iter().map(|value| value.abs()).sum::<f64>() / block.len() as f64;
        let n_real = 1.75 + 0.0 * magnitude;
        let n_imag = 0.05;
        let thickness_nm = 40.0;
        let absorptance = 1.0 - ((n_real - 1.0) / (n_real + 1.0)).powi(2);

        layers.push(PathionToyLayer {
            layer_id,
            pathion_indices: format!("{}-{}", start, stop - 1),
            diag_abs_mean: format_fixed6(magnitude),
            n_real: format_fixed6(n_real),
            n_imag: format_fixed6(n_imag),
            thickness_nm: format_fixed6(thickness_nm),
            tmm_absorptance: format_fixed6(absorptance),
            degeneracy_note: "diagonal-only toy map: uniform layer response".to_string(),
        });
    }
    Ok(layers)
}

pub fn default_c053_layers() -> Result<Vec<PathionToyLayer>, String> {
    let diagonal = build_pathion_diagonal(32)?;
    diagonal_to_layers(&diagonal, 4)
}

pub fn write_c053_summary(path: &Path) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("path {} has no parent directory", path.display()))?;
    std::fs::create_dir_all(parent)
        .map_err(|err| format!("creating parent directory {}: {}", parent.display(), err))?;

    let mut writer = csv::Writer::from_path(path)
        .map_err(|err| format!("creating CSV {}: {}", path.display(), err))?;
    for row in default_c053_layers()? {
        writer
            .serialize(row)
            .map_err(|err| format!("serializing row into {}: {}", path.display(), err))?;
    }
    writer
        .flush()
        .map_err(|err| format!("flushing CSV {}: {}", path.display(), err))?;
    Ok(())
}

/// Transfer-matrix response of the default C-053 stack: its layers in order,
/// complex index `n_real + i n_imag`, air (index 1) on both sides, normal
/// incidence, free-space wavelength `wavelength_nm`.
pub fn c053_stack_response(wavelength_nm: f64) -> Result<StackResponse, String> {
    let layers = default_c053_layers()?;
    let mut indices = Vec::with_capacity(layers.len());
    let mut thicknesses = Vec::with_capacity(layers.len());
    for layer in &layers {
        let parse = |field: &str, text: &str| {
            text.parse::<f64>()
                .map_err(|err| format!("layer {} {field} {text:?}: {err}", layer.layer_id))
        };
        indices.push(Complex64::new(
            parse("n_real", &layer.n_real)?,
            parse("n_imag", &layer.n_imag)?,
        ));
        thicknesses.push(parse("thickness_nm", &layer.thickness_nm)?);
    }
    stack_in_air(&indices, &thicknesses, wavelength_nm)
}

fn stack_in_air(
    indices: &[Complex64],
    thicknesses_nm: &[f64],
    wavelength_nm: f64,
) -> Result<StackResponse, String> {
    if !(wavelength_nm.is_finite() && wavelength_nm > 0.0) {
        return Err("wavelength_nm must be positive and finite".to_string());
    }
    let air = Complex64::new(1.0, 0.0);
    let mut stack = Vec::with_capacity(indices.len() + 2);
    stack.push(air);
    stack.extend_from_slice(indices);
    stack.push(air);
    let result = tmm_reflection(&stack, thicknesses_nm, wavelength_nm, 0.0, true);
    let transmittance = result
        .transmittance
        .ok_or_else(|| "transfer-matrix result carries no transmittance".to_string())?;
    Ok(StackResponse {
        reflectance: result.reflectance,
        transmittance,
        absorptance: 1.0 - result.reflectance - transmittance,
    })
}

fn format_fixed6(value: f64) -> String {
    format!("{value:.6}")
}

#[cfg(test)]
mod tests {
    use super::{
        build_pathion_diagonal, c053_stack_response, default_c053_layers, diagonal_to_layers,
        stack_in_air,
    };
    use num_complex::Complex64;

    const N_STACK: f64 = 1.75;
    const K_STACK: f64 = 0.05;

    #[test]
    fn fixed_diagonal_is_sign_alternating() {
        let diagonal = build_pathion_diagonal(32).expect("default diagonal");
        assert_eq!(diagonal.len(), 32);
        assert_eq!(diagonal[0], 1.0);
        assert_eq!(diagonal[1], -1.0);
        assert_eq!(diagonal[30], 1.0);
        assert_eq!(diagonal[31], -1.0);
    }

    #[test]
    fn layers_are_uniform_for_diagonal_only_mapping() {
        let diagonal = build_pathion_diagonal(32).expect("default diagonal");
        let rows = diagonal_to_layers(&diagonal, 4).expect("default rows");
        assert_eq!(rows.len(), 8);
        assert!(rows.iter().all(|row| row.diag_abs_mean == "1.000000"));
        assert!(rows.iter().all(|row| row.n_real == "1.750000"));
        assert!(rows.iter().all(|row| row.n_imag == "0.050000"));
        assert!(rows.iter().all(|row| row.thickness_nm == "40.000000"));
        assert!(rows.iter().all(|row| row.tmm_absorptance == "0.925620"));
    }

    #[test]
    fn default_rows_wrap_generator() {
        let rows = default_c053_layers().expect("default rows");
        assert_eq!(
            rows.first().expect("at least one row").pathion_indices,
            "0-3"
        );
        assert_eq!(
            rows.last().expect("at least one row").pathion_indices,
            "28-31"
        );
    }

    #[test]
    fn stack_response_components_are_fractions() {
        // A is the residual 1 - R - T, so the bounds on each component are the check.
        for wavelength in [450.0, 550.0] {
            let r = c053_stack_response(wavelength).expect("stack response");
            for (name, value) in [
                ("R", r.reflectance),
                ("T", r.transmittance),
                ("A", r.absorptance),
            ] {
                assert!(
                    value.is_finite() && (0.0..=1.0).contains(&value),
                    "{name} = {value} at {wavelength} nm"
                );
            }
        }
    }

    #[test]
    fn stack_response_at_550_nm_matches_recorded_values() {
        let r = c053_stack_response(550.0).expect("stack response");
        assert!(
            (r.reflectance - 0.0107).abs() < 1e-4,
            "R = {}",
            r.reflectance
        );
        assert!(
            (r.transmittance - 0.6573).abs() < 1e-4,
            "T = {}",
            r.transmittance
        );
        assert!(
            (r.absorptance - 0.3320).abs() < 1e-4,
            "A = {}",
            r.absorptance
        );
    }

    #[test]
    fn uniform_stack_equals_single_slab() {
        let n = Complex64::new(N_STACK, K_STACK);
        for wavelength in [450.0, 550.0, 700.0] {
            let stack = c053_stack_response(wavelength).expect("stack response");
            let slab = stack_in_air(&[n], &[320.0], wavelength).expect("slab response");
            assert!((stack.reflectance - slab.reflectance).abs() < 1e-12);
            assert!((stack.transmittance - slab.transmittance).abs() < 1e-12);
            assert!((stack.absorptance - slab.absorptance).abs() < 1e-12);
        }
    }

    #[test]
    fn stack_absorptance_differs_from_column_value() {
        let r = c053_stack_response(550.0).expect("stack response");
        assert!(r.absorptance > 0.0, "A = {}", r.absorptance);
        let column = 0.925620;
        assert!(
            (r.absorptance - column).abs() > 0.05,
            "stack A = {} (R = {}, T = {}) vs column {column}",
            r.absorptance,
            r.reflectance,
            r.transmittance
        );
    }

    #[test]
    fn lossless_stack_absorbs_nothing() {
        let n = Complex64::new(N_STACK, 0.0);
        let r = stack_in_air(&[n; 8], &[40.0; 8], 550.0).expect("lossless response");
        assert!(r.absorptance.abs() < 1e-12, "A = {}", r.absorptance);
    }

    #[test]
    fn stack_response_rejects_bad_wavelength() {
        assert!(c053_stack_response(0.0).is_err());
        assert!(c053_stack_response(f64::NAN).is_err());
    }
}
