//! E-series infinite-dimensional Kac-Moody algebras.
//!
//! - [`E9RootSystem`] -- `E_9 = E_8^{(1)}` affine extension. Real roots
//!   `alpha + n*delta` for `alpha` an E8 root; imaginary roots `n*delta`.
//! - [`E10RootSystem`] -- hyperbolic Lorentzian extension, conjectured to
//!   encode M-theory symmetries (Damour-Henneaux-Nicolai).
//! - [`E11RootSystem`] -- proposed hidden symmetry of D=11 supergravity (West).
//! - [`ESeriesRootSystem`] -- a unified enum spanning `E_8` through `E_11`.
//!
//! All four use Cartan matrices from [`super::e8_cartan`], [`super::e9_cartan`],
//! [`super::e10_cartan`], and [`super::e11_cartan`] respectively, sharing the
//! branch-at-node-4 numbering with [`crate::lie::e8::root_system`].

use super::*;

/// Twice each coordinate of an integer or half-integer vector.
pub(super) fn doubled(coords: &[f64]) -> Vec<i32> {
    coords
        .iter()
        .map(|&x| {
            assert_eq!(
                (2.0 * x).fract(),
                0.0,
                "coordinate {x} is not a half-integer"
            );
            (2.0 * x) as i32
        })
        .collect()
}

/// E9 = E8^{(1)} root system (affine E8).
///
/// The root system consists of:
/// - Real roots: alpha + n*delta for alpha in E8 roots, n in Z
/// - Imaginary roots: n*delta for n != 0
///   where delta is the null root (minimal imaginary root).
#[derive(Debug, Clone)]
pub struct E9RootSystem {
    /// E8 simple roots (finite part)
    pub e8_simple_roots: Vec<KacMoodyRoot>,
    /// The null root delta
    pub delta: KacMoodyRoot,
    /// Cartan matrix
    pub cartan: GeneralizedCartanMatrix,
}

impl E9RootSystem {
    /// Create the E9 root system.
    pub fn new() -> Self {
        let e8_simple_roots = crate::e8_basis::SIMPLE_ROOTS
            .into_iter()
            .map(|root| KacMoodyRoot::real(doubled(&root)))
            .collect();

        // Delta is the null root corresponding to the affine extension
        // It represents the imaginary direction
        let delta = KacMoodyRoot {
            finite_doubled: vec![0; 8],
            level: 1,
            lorentz_doubled: vec![],
            root_type: RootType::Null,
        };

        Self {
            e8_simple_roots,
            delta,
            cartan: e9_cartan(),
        }
    }

    /// Get the affine simple root (alpha_8 in our numbering).
    /// alpha_8 = delta - theta where theta is the highest root of E8.
    ///
    /// In our 0-indexed root-vector convention:
    ///   theta = 2*alpha_0 + 3*alpha_1 + 4*alpha_2 + 5*alpha_3
    ///         + 6*alpha_4 + 3*alpha_5 + 4*alpha_6 + 2*alpha_7
    ///         = (1, 0, 0, 0, 0, 0, 0, -1)
    pub fn affine_simple_root(&self) -> KacMoodyRoot {
        let labels = [2, 3, 4, 5, 6, 3, 4, 2];
        let mut neg_theta = vec![0; 8];
        for (root, label) in self.e8_simple_roots.iter().zip(labels) {
            for (value, coordinate) in neg_theta.iter_mut().zip(&root.finite_doubled) {
                *value -= label * coordinate;
            }
        }
        KacMoodyRoot::affine(neg_theta, 1)
    }

    /// All 240 E8 roots as level-0 Kac-Moody roots.
    ///
    /// Delegates to [`crate::lie::e8::root_system::generate_e8_roots`], which
    /// shares the branch-at-node-4 convention: 112 integer roots
    /// `(+/-1, +/-1, 0^6)` under permutation plus 128 half-integer roots
    /// `(+/-1/2)^8` with an even number of minus signs.
    pub fn e8_roots(&self) -> Vec<KacMoodyRoot> {
        crate::lie::e8::root_system::generate_e8_roots()
            .into_iter()
            .map(|root| KacMoodyRoot::real(doubled(&root.coords)))
            .collect()
    }

    /// Generate real roots up to a maximum level.
    ///
    /// The real roots of E9 are exactly `alpha + n*delta` for `alpha` ranging
    /// over all 240 E8 roots and `n` an integer, so the output holds 240 roots
    /// at level 0 and 480 per nonzero level pair `{+n, -n}`.
    pub fn real_roots_up_to_level(&self, max_level: u32) -> Vec<KacMoodyRoot> {
        let e8_roots = self.e8_roots();
        let mut roots = e8_roots.clone();

        for level in 1..=max_level {
            for base_root in &e8_roots {
                let mut pos = base_root.clone();
                pos.level = level as i32;
                roots.push(pos);

                let mut neg = base_root.clone();
                neg.level = -(level as i32);
                roots.push(neg);
            }
        }

        roots
    }

    /// Count of imaginary roots at level n (multiplicity).
    /// For E9, imaginary root multiplicity at level n is 8 (dimension of E8 Cartan).
    pub fn imaginary_root_multiplicity(&self, level: i32) -> usize {
        if level == 0 {
            0 // No imaginary roots at level 0
        } else {
            8 // Cartan subalgebra dimension
        }
    }
}

impl Default for E9RootSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// E10 root system (hyperbolic, Lorentzian).
///
/// E10 is the over-extended E8, conjectured to be a symmetry of M-theory.
/// Its root lattice has signature (9, 1) - Lorentzian.
#[derive(Debug, Clone)]
pub struct E10RootSystem {
    /// E9 embedded in E10
    pub e9_roots: E9RootSystem,
    /// The hyperbolic extension direction
    pub hyperbolic_coord: i32,
    /// Cartan matrix
    pub cartan: GeneralizedCartanMatrix,
}

impl E10RootSystem {
    /// Create the E10 root system.
    pub fn new() -> Self {
        Self {
            e9_roots: E9RootSystem::new(),
            hyperbolic_coord: 0,
            cartan: e10_cartan(),
        }
    }

    /// The signature of the E10 root lattice: (9, 1).
    pub fn signature() -> (usize, usize) {
        (9, 1) // 9 positive, 1 negative eigenvalue
    }

    /// Inner product for E10 (Lorentzian).
    /// Standard realization uses 8D finite space + 2D Lorentzian extension (+1, -1).
    pub fn inner_product(&self, a: &KacMoodyRoot, b: &KacMoodyRoot) -> f64 {
        Self::inner_product_times_four(a, b) as f64 * 0.25
    }

    /// Four times the inner product, exact in the doubled coordinates.
    fn inner_product_times_four(a: &KacMoodyRoot, b: &KacMoodyRoot) -> i64 {
        let term = |x: i32, y: i32| i64::from(x) * i64::from(y);

        // Finite part: positive definite (E8 inner product)
        let mut result: i64 = a
            .finite_doubled
            .iter()
            .zip(&b.finite_doubled)
            .map(|(&x, &y)| term(x, y))
            .sum();

        // Lorentzian extension (2D): signature (+1, -1)
        let (al, bl) = (&a.lorentz_doubled, &b.lorentz_doubled);
        if al.len() >= 2 && bl.len() >= 2 {
            result += term(al[0], bl[0]); // Spacelike
            result -= term(al[1], bl[1]); // Timelike
        } else if !al.is_empty() && !bl.is_empty() {
            // Fallback for 1D: assume timelike if it's the only one
            result -= term(al[0], bl[0]);
        }

        // Ignore level for E10 since we use lorentz_doubled instead for consistency
        result
    }

    /// Generate simple roots for E10.
    pub fn simple_roots(&self) -> Vec<KacMoodyRoot> {
        let mut roots = Vec::with_capacity(10);

        // E8 simple roots: (alpha_i, 0, 0)
        let e8_roots = &self.e9_roots.e8_simple_roots;
        for root in e8_roots {
            let mut r = root.clone();
            r.lorentz_doubled = vec![0, 0];
            roots.push(r);
        }

        // The affine node carries the negative highest root in the finite part.
        roots.push(KacMoodyRoot {
            finite_doubled: self.e9_roots.affine_simple_root().finite_doubled,
            level: 0,
            lorentz_doubled: vec![2, 2],
            root_type: RootType::Real,
        });

        // E10 hyperbolic extension (alpha_9): (0, -1.5, -0.5)
        roots.push(KacMoodyRoot {
            finite_doubled: vec![0; 8],
            level: 0,
            lorentz_doubled: vec![-3, -1],
            root_type: RootType::Real,
        });

        roots
    }

    /// Check if a root is timelike, spacelike, or null.
    pub fn causal_type(&self, root: &KacMoodyRoot) -> &'static str {
        match Self::inner_product_times_four(root, root).signum() {
            1 => "spacelike",
            -1 => "timelike",
            _ => "null",
        }
    }
}

impl Default for E10RootSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// E11 root system (very extended E8).
///
/// E11 is proposed as a hidden symmetry of 11D supergravity (West 2001).
/// Its structure is even more complex than E10.
#[derive(Debug, Clone)]
pub struct E11RootSystem {
    /// E10 embedded in E11
    pub e10_base: E10RootSystem,
    /// Cartan matrix
    pub cartan: GeneralizedCartanMatrix,
}

impl E11RootSystem {
    /// Create the E11 root system.
    pub fn new() -> Self {
        Self {
            e10_base: E10RootSystem::new(),
            cartan: e11_cartan(),
        }
    }

    /// The signature of the E11 Cartan matrix: (10, 1).
    ///
    /// The E_n Cartan determinant is 9 - n, so det(E11) = -2. A negative
    /// determinant of a nondegenerate symmetric matrix requires an odd number
    /// of negative eigenvalues, and E11 contains the (9, 1) E10 lattice, so
    /// exactly one eigenvalue is negative.
    pub fn signature() -> (usize, usize) {
        (10, 1)
    }

    /// Connection to 11D supergravity (informational).
    pub fn supergravity_connection() -> &'static str {
        "E11 is conjectured to be a symmetry of 11D supergravity. \
         Its level decomposition under GL(11) gives the graviton, \
         3-form, 6-form, and dual graviton representations. \
         Reference: West (2001), Class. Quantum Grav. 18, 4443."
    }

    /// Representations of `gl(11)` at the levels 1 to `max_level`, computed by [`GravityLine`].
    ///
    /// Level 0 is `gl(11)` itself, of dimension 121, which holds the graviton. Levels 1, 2 and 3 are the
    /// 3-form (M2-brane), the 6-form (M5-brane) and the dual graviton. Level 4 holds the diagrams with
    /// columns `[10, 1, 1]`, `[9, 3]` and `[11, 1]`.
    pub fn mtheory_level_decomposition(max_level: i64) -> Vec<(i64, LevelEntry)> {
        let mut line = GravityLine::new(11);
        (1..=max_level)
            .flat_map(|level| {
                line.level(level)
                    .into_iter()
                    .map(move |entry| (level, entry))
            })
            .filter(|(_, entry)| entry.outer_multiplicity != 0)
            .collect()
    }
}

impl Default for E11RootSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Unified interface for E-series root systems.
#[derive(Debug, Clone)]
pub enum ESeriesRootSystem {
    E8(Box<crate::lie::e8::root_system::E8Lattice>),
    E9(E9RootSystem),
    E10(E10RootSystem),
    E11(E11RootSystem),
}

impl ESeriesRootSystem {
    /// Get the rank of the root system.
    pub fn rank(&self) -> usize {
        match self {
            ESeriesRootSystem::E8(_) => 8,
            ESeriesRootSystem::E9(_) => 9,
            ESeriesRootSystem::E10(_) => 10,
            ESeriesRootSystem::E11(_) => 11,
        }
    }

    /// Get the classification.
    pub fn classification(&self) -> KacMoodyType {
        match self {
            ESeriesRootSystem::E8(_) => KacMoodyType::Finite,
            ESeriesRootSystem::E9(_) => KacMoodyType::Affine,
            ESeriesRootSystem::E10(_) => KacMoodyType::Hyperbolic,
            ESeriesRootSystem::E11(_) => KacMoodyType::Indefinite,
        }
    }

    /// Is the Weyl group finite?
    pub fn has_finite_weyl_group(&self) -> bool {
        matches!(self, ESeriesRootSystem::E8(_))
    }

    /// Physics applications.
    pub fn physics_applications(&self) -> Vec<&'static str> {
        match self {
            ESeriesRootSystem::E8(_) => vec![
                "Heterotic string theory (E8 x E8)",
                "Grand unified theories",
                "Moonshine connections to Monster group",
            ],
            ESeriesRootSystem::E9(_) => vec![
                "2D conformal field theory",
                "Affine Lie algebras in string theory",
                "WZW models",
            ],
            ESeriesRootSystem::E10(_) => vec![
                "M-theory hidden symmetry (Damour-Henneaux-Nicolai)",
                "Cosmological billiards near spacelike singularities",
                "BKL dynamics of general relativity",
            ],
            ESeriesRootSystem::E11(_) => vec![
                "11D supergravity symmetry (West)",
                "M-theory duality unification",
                "Form field democracy",
            ],
        }
    }
}
