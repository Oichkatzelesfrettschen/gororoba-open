//! # Quark-Gluon Plasma Scaling
//!
//! ## Method
//!
//! `qgp_scaling` computes collision geometry with the optical Glauber model and fits the
//! energy loss ansatz
//!
//! $$\epsilon \propto K\, \frac{dN_{ch}/dy}{A_\perp}\, L^\beta,$$
//!
//! where $L$ is the path length of a parton in the medium.
//!
//! Lattice QCD places the crossover near $T_c = 156$ MeV. The small ratio of shear viscosity
//! to entropy density marks a strongly coupled fluid.
//!
//! ## Registry claims
//!
//! - C-840 (Refuted): optical Glauber participant numbers match the published ALICE values
//!   within 5% in each centrality bin.
//! - C-937 (Closed/Source-Insufficient): the exponent $\beta$ is robust when Monte Carlo
//!   geometry replaces the optical one.
//! - C-939 (Provisional): the Arleo-Falmagne ansatz has a lower BIC than a fractional
//!   Langevin model on ALICE Pb-Pb data.
//! - C-791 (Refuted): a peak in the ALICE data signals a sedenion lattice.
//!
//! ## Withdrawn
//!
//! - The plasma as a sedenion fluid whose viscosity follows from 3/8. No transport
//!   coefficient was derived.
