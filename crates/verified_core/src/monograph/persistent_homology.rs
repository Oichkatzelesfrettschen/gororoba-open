//! # Topology of the Sedenion Zero Divisors
//!
//! ## Standard results
//!
//! The zero divisors of fixed norm in the sedenions form a space homeomorphic to the
//! Stiefel manifold $V_2(\mathbb{R}^7)$ of dimension 11, and the pairs $(x, y)$ of fixed norms
//! with $xy = 0$ form a space homeomorphic to $G_2$ (Moreno 1998). Reggiani (2024) describes
//! the induced metrics.
//!
//! - C-005 (Verified): these identifications follow from the cited work.
//! - C-1461 (Refuted): the normalized zero divisors form $V_2(\mathbb{R}^8)$.
//!
//! ## Homology
//!
//! $V_2(\mathbb{R}^7)$ is the unit tangent bundle of $S^6$, whose Euler characteristic is 2.
//! The Gysin sequence gives
//!
//! | Degree | Integral homology |
//! | :---: | :--- |
//! | 0 | $\mathbb{Z}$ |
//! | 5 | $\mathbb{Z}/2$ |
//! | 11 | $\mathbb{Z}$ |
//! | other | 0 |
//!
//! The manifold is closed, orientable and simply connected. Torsion in degree 5 is no sign
//! of a non-orientable space. Over $\mathbb{Z}/2$ a persistence computation should find
//! classes in degrees 0, 5, 6 and 11.
//!
//! ## Withdrawn
//!
//! - A class in degree 3, a non-orientable internal symmetry, and a friction caused by the
//!   torsion. The homology excludes the first two, and the third had no mechanism.
