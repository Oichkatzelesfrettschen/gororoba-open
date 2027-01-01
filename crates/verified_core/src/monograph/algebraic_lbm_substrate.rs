//! # The D3Q19 Lattice Boltzmann Solver
//!
//! ## Method
//!
//! The `lbm_3d` crate advances nineteen discrete populations per cell (D3Q19) with a
//! BGK or MRT collision. At low Mach number the scheme recovers the Navier-Stokes
//! equations with the kinematic viscosity
//!
//! $$\nu = c_s^2 (\tau - 1/2), \qquad c_s^2 = 1/3,$$
//!
//! in lattice units (Kruger et al., *The Lattice Boltzmann Method*, 2017).
//! `lbm_3d::dm_force` adds a body force for heliosphere runs. A relaxation time
//! $\tau$ may vary in space; that is a modeling input, and the scheme gives it no
//! algebraic meaning.
//!
//! ## Registry claims
//!
//! - C-1746 (Verified): the open-boundary transport instrument passes its packet and
//!   face-sum tests.
//! - C-1165 (Refuted): a sedenion zero-divisor coupling suppresses a lattice ghost
//!   resonance.
//!
//! ## Withdrawn
//!
//! - A lower bound on $\tau$ set by non-associativity. The solver has no such bound,
//!   and no derivation gives one.
//! - The Kraichnan $k^{-3}$ spectrum as a target for the vacuum energy density. The
//!   spectrum belongs to forced two-dimensional turbulence (Kraichnan 1967), and the
//!   recovery of Navier-Stokes on a lattice says nothing about the vacuum.
