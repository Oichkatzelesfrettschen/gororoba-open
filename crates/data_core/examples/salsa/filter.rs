// SPDX-License-Identifier: MIT
fn median(mut sample: Vec<f64>) -> f64 {
    sample.sort_unstable_by(f64::total_cmp);
    sample[(sample.len() - 1) / 2].midpoint(sample[sample.len() / 2])
}

// SALSA clip_rfi_spikes estimates the local scale outside a central gap.
// All replacements within a pass use the same input spectrum.
pub(super) fn filter(mut power: Vec<f64>) -> Vec<f64> {
    let n = power.len();
    for _ in 0..2 {
        let smooth: Vec<_> = (0..n)
            .map(|i| median(power[i.saturating_sub(64)..n.min(i + 65)].to_vec()))
            .collect();
        let residual: Vec<_> = power.iter().zip(&smooth).map(|(p, b)| p - b).collect();
        for (i, &value) in residual.iter().enumerate() {
            let ring: Vec<_> = (i.saturating_sub(24)..n.min(i + 25))
                .filter(|j| i.abs_diff(*j) > 4)
                .map(|j| residual[j])
                .collect();
            let location = median(ring.clone());
            let sigma = 1.4826 * median(ring.into_iter().map(|x| (x - location).abs()).collect());
            if sigma > 0.0 && value - location > 4.5 * sigma {
                let pad = i.saturating_sub(3)..n.min(i + 4);
                power[pad.clone()].copy_from_slice(&smooth[pad]);
            }
        }
    }
    power
}
