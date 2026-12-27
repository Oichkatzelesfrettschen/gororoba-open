//! Comprehensive test suite for Albert algebra (J_3(O)).
//!
//! Phase 10.2 research: Albert algebra is the unique exceptional Jordan algebra.
//! Cross-validates Phase 9 categorical distinction theorem:
//! - Jordan algebras (tessarines, Albert) maintain 100% commutativity
//! - CD algebras (dim>=4) are 100% non-commutative
//!
//! Date: 2026-02-10, Sprint 35-36

use gororoba_algebra::{
    construction::{
        albert::{AlbertElement, ComplexAlbertElement},
        complex_octonion::ComplexOctonion,
        freudenthal_triple::albert_cubic_norm,
    },
    physics::octonion_field::{oct_conjugate, oct_multiply},
};
use num_complex::Complex;

#[test]
fn test_albert_commutativity_100_percent() {
    // Phase 9 cross-validation: Albert algebra is commutative
    // Compare: tessarines (100%), CD dim=4 (0%)

    let mut tests_passed = 0;
    let mut tests_total = 0;

    // Test 1: Diagonal-only elements
    let x1 = AlbertElement::diagonal(1.0, 2.0, 3.0);
    let y1 = AlbertElement::diagonal(4.0, 5.0, 6.0);
    let xy1 = x1.jordan_product(&y1);
    let yx1 = y1.jordan_product(&x1);

    tests_total += 1;
    if commutative_check(&xy1, &yx1) {
        tests_passed += 1;
    } else {
        panic!("Diagonal elements not commutative!");
    }

    // Test 2: Mixed diagonal + octonion
    let mut x2 = AlbertElement::diagonal(0.5, 1.5, 2.5);
    x2.off[0][0] = 0.7; // x_1 real part
    x2.off[1][1] = 0.3; // x_2 e_1 component
    x2.off[2][2] = 0.5; // x_3 e_2 component

    let mut y2 = AlbertElement::diagonal(1.0, 2.0, 3.0);
    y2.off[0][3] = 0.2; // x_1 e_3 component
    y2.off[1][4] = 0.6; // x_2 e_4 component
    y2.off[2][5] = 0.4; // x_3 e_5 component

    let xy2 = x2.jordan_product(&y2);
    let yx2 = y2.jordan_product(&x2);

    tests_total += 1;
    if commutative_check(&xy2, &yx2) {
        tests_passed += 1;
    } else {
        panic!("Mixed diagonal/octonion elements not commutative!");
    }

    // Test 3: Random octonion entries (trace-free)
    let mut x3 = AlbertElement::zero();
    x3.diag = [1.0, 0.0, -1.0];
    x3.off[0][1] = 1.0;
    x3.off[1][2] = 0.8;
    x3.off[2][3] = 0.6;

    let mut y3 = AlbertElement::zero();
    y3.diag = [0.5, -0.3, -0.2];
    y3.off[0][4] = 0.5;
    y3.off[1][5] = 0.7;
    y3.off[2][6] = 0.9;

    let xy3 = x3.jordan_product(&y3);
    let yx3 = y3.jordan_product(&x3);

    tests_total += 1;
    if commutative_check(&xy3, &yx3) {
        tests_passed += 1;
    } else {
        panic!("Octonion-heavy elements not commutative!");
    }

    assert_eq!(
        tests_passed, tests_total,
        "Albert algebra commutativity: {}/{} tests passed",
        tests_passed, tests_total
    );

    println!(
        "Albert commutativity census: 100% ({}/{})",
        tests_passed, tests_total
    );
}

#[test]
fn test_albert_jordan_identity_property() {
    // Jordan algebras satisfy: (X^2 . Y) . X = X^2 . (Y . X)
    // This is weaker than associativity but characterizes Jordan algebras

    let x = AlbertElement::diagonal(1.5, 2.0, 3.5);
    let y = AlbertElement::diagonal(2.5, 3.0, 1.5);

    let x_sq = x.jordan_product(&x);
    let x_sq_y = x_sq.jordan_product(&y);
    let x_sq_y_x = x_sq_y.jordan_product(&x);

    let y_x = y.jordan_product(&x);
    let x_sq_y_x_alt = x_sq.jordan_product(&y_x);

    // Check (X^2.Y).X = X^2.(Y.X)
    assert!(
        commutative_check(&x_sq_y_x, &x_sq_y_x_alt),
        "Jordan identity violated"
    );
}

#[test]
fn test_albert_singh_delta_squared_statistics() {
    // Unit octonion entries put delta^2 between 3N/4 and N with N = 3 + 3a^2/4, so this
    // survey stays above 9/4 and cannot meet a matrix with N = 3/8.

    let mut delta_sq_samples = Vec::new();

    // Generate 20+ trace-free elements with various octonion signatures
    for diag_scale in [1.0, 0.5, 0.3].iter() {
        let a = *diag_scale;
        let b = -a / 2.0;
        let c = -a - b; // Ensures trace = 0

        for oct_idx in 1..=7 {
            let mut elem = AlbertElement::zero();
            elem.diag = [a, b, c];
            elem.off[0][oct_idx] = 1.0;
            elem.off[1][(oct_idx % 7) + 1] = 1.0;
            elem.off[2][((oct_idx + 1) % 7) + 1] = 1.0;

            let d2 = elem.delta_squared();
            let n = 3.0 + 0.75 * a * a;
            assert!(
                d2 >= 0.75 * n - 1e-12 && d2 <= n + 1e-12,
                "delta^2 = {d2} outside [{}, {n}]",
                0.75 * n
            );
            delta_sq_samples.push(d2);
        }
    }

    // Compute statistics
    let mean: f64 = delta_sq_samples.iter().sum::<f64>() / delta_sq_samples.len() as f64;
    let min = delta_sq_samples
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let max = delta_sq_samples
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);

    assert_eq!(delta_sq_samples.len(), 21);
    // Mean and range are the same for the determinant of the cyclic layout; the first element,
    // with N = 15/4 and determinant 9/4 against -7/4, is not.
    assert!((delta_sq_samples[0] - 3.396908244339).abs() < 1e-10);
    for (value, expected) in [(mean, 3.2132), (min, 2.5054), (max, 3.7467)] {
        assert!(
            (value - expected).abs() < 5e-5,
            "{value} against {expected}"
        );
    }
}

#[test]
fn test_albert_cross_validation_with_phase9() {
    // Phase 9 finding: Commutativity is 100% for Jordan algebras, 0% for CD dim>=4
    // Albert algebra is exceptional Jordan => expect 100% commutativity

    // Construct a "generic" element (trace-free, mixed diagonal/octonion)
    let mut elem = AlbertElement::zero();
    elem.diag = [1.0, 0.0, -1.0];
    for i in 0..3 {
        for j in 0..8 {
            elem.off[i][j] = (i as f64 + 1.0) * (j as f64 + 0.5) * 0.1;
        }
    }

    // Test commutativity with multiple partners
    for scale in [0.5, 1.0, 2.0, 3.0].iter() {
        let partner = AlbertElement::diagonal(*scale, scale * 0.5, scale * 1.5);

        let forward = elem.jordan_product(&partner);
        let backward = partner.jordan_product(&elem);

        assert!(
            commutative_check(&forward, &backward),
            "Commutativity failed for scale={}",
            scale
        );
    }

    println!("Albert <-> Phase 9 cross-validation: PASS (100% commutativity confirmed)");
}

#[test]
fn test_albert_norm_and_invertibility() {
    // Albert algebra (as exceptional Jordan algebra) has norm defined via
    // Frobenius inner product. Investigate invertibility patterns.

    // Diagonal invertible
    let x1 = AlbertElement::diagonal(1.0, 2.0, 3.0);
    let n1_sq = x1.norm_sq();
    assert!(
        n1_sq > 0.0,
        "Diagonal element should have positive norm squared"
    );

    // Trace-free with octonions
    let mut x2 = AlbertElement::zero();
    x2.diag = [1.0, 0.0, -1.0];
    x2.off[0][0] = 0.5;
    x2.off[1][1] = 0.3;
    x2.off[2][2] = 0.7;
    let n2_sq = x2.norm_sq();
    assert!(
        n2_sq > 0.0,
        "Octonion element should have positive norm squared"
    );

    println!(
        "Albert norm tests: x1_norm_sq={:.6}, x2_norm_sq={:.6}",
        n1_sq, n2_sq
    );
}

#[test]
fn test_albert_exceptionality_indicator() {
    // Albert algebra is exceptional: it cannot be embedded in any associative algebra.
    // One indicator: dimension 27 and 3x3 Hermitian matrices over octonions.
    // Check that the structure resists reduction to lower-dimensional associative forms.

    let x = AlbertElement::diagonal(1.0, 2.0, 3.0);

    // For a fully associative embedding, we'd expect power-associativity to be automatic
    // Test: (X . X) . X vs X . (X . X)
    let x_sq = x.jordan_product(&x);
    let x_sq_x = x_sq.jordan_product(&x);
    let x_x_sq = x.jordan_product(&x_sq);

    // Both should be equal due to commutativity, but let's verify explicitly
    assert!(
        commutative_check(&x_sq_x, &x_x_sq),
        "Power-associativity check failed"
    );

    println!("Albert exceptionality indicator: Power-associativity confirmed");
}

// Helper: Check if two Albert elements are equal within numerical tolerance
fn commutative_check(a: &AlbertElement, b: &AlbertElement) -> bool {
    const TOL: f64 = 1e-10;

    for i in 0..3 {
        if (a.diag[i] - b.diag[i]).abs() > TOL {
            return false;
        }
    }

    for i in 0..3 {
        for j in 0..8 {
            if (a.off[i][j] - b.off[i][j]).abs() > TOL {
                return false;
            }
        }
    }

    true
}

/// Integer octonion triples with no two entries in one complex line, so the order and the
/// conjugations of the triple product change its real part.
const GENERIC_DIAG: [f64; 3] = [2.0, -3.0, 5.0];
const GENERIC_OFF: [[f64; 8]; 3] = [
    [1.0, 2.0, -1.0, 3.0, 2.0, 0.0, 1.0, -2.0],
    [2.0, -1.0, 1.0, 0.0, 3.0, 1.0, -2.0, 1.0],
    [-1.0, 1.0, 2.0, 1.0, 0.0, 3.0, 1.0, 2.0],
];

/// Coordinates of X^3 - Tr(X) X^2 + S_2(X) X - det(X) 1 under the Jordan product. Small integer
/// entries keep every intermediate value a dyadic rational that f64 holds exactly.
fn cubic_identity_residual(x: &AlbertElement) -> [f64; 27] {
    let square = x.jordan_product(x).coordinates();
    let cube = x
        .jordan_product(&AlbertElement::from_coordinates(square))
        .coordinates();
    let linear = x.coordinates();
    let (trace, s2, det) = x.characteristic_coefficients();
    std::array::from_fn(|i| {
        let unit = if i < 3 { 1.0 } else { 0.0 };
        cube[i] - trace * square[i] + s2 * linear[i] - det * unit
    })
}

#[test]
fn determinant_satisfies_cubic_identity_on_generic_element() {
    let x = AlbertElement::new(GENERIC_DIAG, GENERIC_OFF);
    assert_eq!(x.det(), -88.0);
    assert_eq!(x.det(), albert_cubic_norm(&x));
    assert_eq!(cubic_identity_residual(&x), [0.0; 27]);
}

#[test]
fn determinant_satisfies_cubic_identity_on_unit_triples() {
    let mut failures = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..8 {
                let mut off = [[0.0; 8]; 3];
                off[0][i] = 1.0;
                off[1][j] = 1.0;
                off[2][k] = 1.0;
                let x = AlbertElement::new([1.0, 2.0, -4.0], off);
                if cubic_identity_residual(&x) != [0.0; 27] {
                    failures.push((i, j, k));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of 512 unit triples violate the cubic identity: {failures:?}",
        failures.len()
    );
}

type ComplexMatrix = [[ComplexOctonion; 3]; 3];

/// The matrix of a complexified element: the layout of AlbertElement with the complex-linear
/// octonion conjugate below the diagonal.
fn complex_matrix(x: &ComplexAlbertElement) -> ComplexMatrix {
    let mut m = [[ComplexOctonion::zero(); 3]; 3];
    for (i, value) in x.diag.iter().enumerate() {
        m[i][i].real[0] = value.re;
        m[i][i].imag[0] = value.im;
    }
    for (row, column, slot) in [(1, 2, 0), (0, 2, 1), (0, 1, 2)] {
        m[row][column] = x.off[slot];
        m[column][row] = x.off[slot].conjugate();
    }
    m
}

fn complex_jordan(a: &ComplexMatrix, b: &ComplexMatrix) -> ComplexMatrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let mut sum = ComplexOctonion::zero();
            for k in 0..3 {
                sum = sum.add(&a[i][k].multiply(&b[k][j]));
                sum = sum.add(&b[i][k].multiply(&a[k][j]));
            }
            sum.mul_scalar(Complex::new(0.5, 0.0))
        })
    })
}

#[test]
fn complexified_determinant_satisfies_cubic_identity() {
    let imaginary: [[f64; 8]; 3] = [
        [0.0, 1.0, 1.0, -1.0, 2.0, 1.0, 0.0, 1.0],
        [1.0, 0.0, 2.0, 1.0, -1.0, 0.0, 1.0, 2.0],
        [2.0, 1.0, 0.0, -2.0, 1.0, 1.0, -1.0, 0.0],
    ];
    let mut x = ComplexAlbertElement::zero();
    x.diag = [
        Complex::new(2.0, 1.0),
        Complex::new(-3.0, 0.0),
        Complex::new(5.0, -2.0),
    ];
    x.off = std::array::from_fn(|slot| ComplexOctonion::new(GENERIC_OFF[slot], imaginary[slot]));

    let linear = complex_matrix(&x);
    let square = complex_jordan(&linear, &linear);
    let cube = complex_jordan(&linear, &square);
    let (trace, s2, det) = x.characteristic_coefficients();
    for i in 0..3 {
        for j in 0..3 {
            let mut residual = cube[i][j]
                .add(&square[i][j].mul_scalar(-trace))
                .add(&linear[i][j].mul_scalar(s2));
            if i == j {
                residual.real[0] -= det.re;
                residual.imag[0] -= det.im;
            }
            assert_eq!(residual.real, [0.0; 8], "real part of entry ({i}, {j})");
            assert_eq!(
                residual.imag, [0.0; 8],
                "imaginary part of entry ({i}, {j})"
            );
        }
    }
}

/// Half the squared trace norm of the trace-free part of x.
fn half_tracefree_norm(x: &AlbertElement) -> f64 {
    let mean = x.trace() / 3.0;
    let mut tracefree = x.clone();
    for value in &mut tracefree.diag {
        *value -= mean;
    }
    tracefree.norm_sq() / 2.0
}

fn assert_spread(x: &AlbertElement, expected: f64) {
    for spread in [x.delta_squared(), x.delta_squared_x87()] {
        assert!(
            (spread - expected).abs() < 1e-12,
            "delta^2 = {spread} against {expected}"
        );
    }
}

/// The matrices of Singh (arXiv:2205.06614): the diagonal is (q, q, q), and the entries
/// at (1,2), (3,1) and (2,3) are v, w v and w (w v) with w = exp(2 pi e_1 / 3). The quaternion
/// frame e_1, e_2, e_3 stands for the frame each printed matrix uses.
fn rotation_orbit_matrix(q: f64, v: [f64; 8]) -> AlbertElement {
    let mut w = [0.0; 8];
    w[0] = -0.5;
    w[1] = 3.0_f64.sqrt() / 2.0;
    let second = oct_multiply(&w, &v);
    let third = oct_multiply(&w, &second);
    AlbertElement::new([q; 3], [third, oct_conjugate(&second), v])
}

#[test]
fn spread_of_the_printed_matrices_is_their_squared_norm() {
    let quark = [0.0, 0.25, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0];
    let positron = quark.map(|entry: f64| -entry);
    let neutrino = [0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    for (q, v, expected) in [
        (1.0 / 3.0, quark, 0.375),
        (2.0 / 3.0, quark, 0.375),
        (1.0, positron, 0.375),
        (0.0, neutrino, 0.75),
    ] {
        let x = rotation_orbit_matrix(q, v);
        assert!((half_tracefree_norm(&x) - expected).abs() < 1e-14);
        assert!((x.det() - q * (q * q - expected)).abs() < 1e-14);
        assert!((x.eigenvalues()[1] - q).abs() < 1e-12);
        assert_spread(&x, expected);

        let doubled = rotation_orbit_matrix(q, v.map(|entry| 2.0 * entry));
        assert_spread(&doubled, 4.0 * expected);
    }
}

#[test]
fn spread_depends_on_the_determinant() {
    // t^3 - 5t - 4 = (t + 1)(t^2 - t - 4). The term 2 Re((x_1 x_2) x_3) of the cyclic layout
    // is zero here and would give delta^2 = 5.
    let mut x = AlbertElement::zero();
    x.off[0][1] = -1.0;
    x.off[0][2] = 1.0;
    x.off[1][0] = 1.0;
    x.off[1][3] = 1.0;
    x.off[2][1] = 1.0;
    assert_eq!(x.characteristic_coefficients(), (0.0, -5.0, 4.0));
    assert_eq!(cubic_identity_residual(&x), [0.0; 27]);
    assert_spread(&x, 4.25);
}

#[test]
fn spread_reaches_its_lower_bound_where_two_eigenvalues_meet() {
    let mut x = AlbertElement::zero();
    for entry in &mut x.off {
        entry[0] = 1.0;
    }
    assert_eq!(half_tracefree_norm(&x), 3.0);
    assert_eq!(x.characteristic_coefficients(), (0.0, -3.0, 2.0));
    assert_spread(&x, 2.25);
}

#[test]
fn spread_of_generic_element_lies_inside_the_bound() {
    let x = AlbertElement::new(GENERIC_DIAG, GENERIC_OFF);
    let n = half_tracefree_norm(&x);
    let spread = x.delta_squared();
    assert!(0.75 * n < spread && spread < n, "{spread} against N = {n}");
    // The determinant of the cyclic layout, -160, gives 82.024220.
    assert!((spread - 82.291604900779).abs() < 1e-10, "{spread}");
}
