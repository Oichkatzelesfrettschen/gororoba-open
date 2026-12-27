#[cfg(test)]
mod tests {
    use crate::{
        albert_bridge::{albert_delta_sq, embed_to_albert},
        state::TwoQubitState,
    };
    use nalgebra::{Matrix3, Vector3};

    fn assert_close(value: f64, expected: f64) {
        assert!(
            (value - expected).abs() < 1e-12,
            "delta^2 = {value} against {expected}"
        );
    }

    #[test]
    fn test_albert_embedding_and_singh_attractor() {
        // Triplet mixture: N = |T|^2 = 1/3 and a zero determinant of the trace-free part.
        let t = Matrix3::<f64>::identity().scale(1.0 / 3.0);
        let a = Vector3::zeros();
        let b = Vector3::zeros();
        let state = TwoQubitState::from_ab_t(&a, &b, &t);
        assert_close(albert_delta_sq(&state, &a, &b, &t), 1.0 / 3.0);

        // With the diagonal (1, 0, -1): N = 4/3 and determinant -1/9. The value is
        // N - 3 m^2 / 4 for the middle root m of t^3 - N t + 1/9.
        let mut shifted = embed_to_albert(&state, &a, &b, &t);
        shifted.diag = [1.0, 0.0, -1.0];
        assert_close(shifted.delta_squared(), 1.328_069_734_893_387);
    }

    #[test]
    fn polarized_product_state_fixes_the_determinant_term() {
        // N = 3 and determinant 8/9. The triple term of the cyclic layout has determinant
        // -88/243 here and gives 2.988963.
        let a = Vector3::new(2.0, 1.0, 2.0) / 3.0;
        let t = a * a.transpose();
        let state = TwoQubitState::from_ab_t(&a, &a, &t);
        assert_close(albert_delta_sq(&state, &a, &a, &t), 2.929_850_371_159_855);
    }
}
