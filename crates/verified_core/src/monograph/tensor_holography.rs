//! # Entanglement Entropy and MERA
//!
//! ## Standard results
//!
//! - Ryu and Takayanagi (2006): in holographic theories the entropy of a boundary region is
//!   $S_A = \mathrm{Area}(\gamma_A)/4G_N$ at leading order, with $\gamma_A$ the minimal bulk
//!   surface.
//! - A multiscale entanglement renormalization ansatz of isometries and disentanglers
//!   bounds the entropy of an interval of $L$ sites by a multiple of $\log L$ (Vidal 2008).
//!
//! `quantum_core::holographic::compute_min_cut` finds the minimal cut of a lattice.
//! `quantum_core::holographic_entropy` evaluates two closed formulas, $\tfrac13 \log_2 L$ and
//! $\tfrac12 \log_2 L + 0.05 \sqrt{L}$, and builds no network. The second formula is assumed.
//!
//! ## Registry claims
//!
//! - C-052 (Provisional): the MERA circuit produces $S \sim \log L$.
//! - C-925 (Refuted): an entropy at 3/8 selects a Barbero-Immirzi value.
//!
//! ## Withdrawn
//!
//! - Disentanglers made of sedenion zero divisors. A disentangler is a unitary matrix, and
//!   matrices compose associatively.
//! - Convergence of a bond density to 3/8. The simulation took 3/8 as its input.
