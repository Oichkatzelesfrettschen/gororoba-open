//! # Monograph: Cayley-Dickson Algebra and Its Proposed Bridges to Physics
//!
//! Each chapter separates three kinds of text. A standard result names its source. A
//! registry claim carries its identifier and its status as `C-123 (Status)`, and the status
//! belongs to the sentence that follows, so a refuted sentence is false as stated. The
//! section "Withdrawn" lists statements of earlier versions that no evidence carries, with
//! the reason.
//!
//! `tests/monograph_claims.rs` compares every cited status with the registry.
//!
//! ## Table of Contents
//! 1. [Foundations of Non-Associative Geometry](foundations)
//! 2. [Perfect Metamaterial Absorbers and the Transfer Matrix Method](optics)
//! 3. [Parametrized Post-Newtonian Constraints](gr_cosmology)
//! 4. [Synthesis: Bridges Tested So Far](synthesis)
//! 5. [Signs on the Sedenion Lines](imbalance_derivation)
//! 6. [The Steane Code and the Fano Plane](qec_duality)
//! 7. [The Project Book](book)
//! 8. [The Sign Function of the Tower](mathematics)
//! 9. [Two-Dimensional Turbulence and Dimensional Reduction](viscous_vacuum)
//! 10. [Falsifiable Postulates and Their Outcomes](theses)
//! 11. [The 42 Assessors and the 7 Box-Kites](topology_42)
//! 12. [The 512-Dimensional Feature in Pulsar Timing Data](nanograv_resonance)
//! 13. [The Pioneer Anomaly](pioneer_transition)
//! 14. [Status of the Experimental Lanes](experimental_synthesis)
//! 15. [The Area Spectrum and the Number 42](holographic_area)
//! 16. [The Clifford Algebra Cl(9) and the Number 496](cl9_unification)
//! 17. [Zero Divisors of the Pathions](pathionic_resonance)
//! 18. [The Euclidean Schwarzschild Negative Mode](black_hole_stability)
//! 19. [Associahedra and the Associator](stasheff_homotopy)
//! 20. [Topology of the Sedenion Zero Divisors](persistent_homology)
//! 21. [Fast Radio Bursts and the Macquart Relation](macquart_cosmology)
//! 22. [Warp Metrics and Energy Conditions](warp_algebra_bridge)
//! 23. [Entanglement Entropy and MERA](tensor_holography)
//! 24. [The Neural Homotopy Crate](neural_homotopy_surrogate)
//! 25. [The D3Q19 Lattice Boltzmann Solver](algebraic_lbm_substrate)
//! 26. [Spatial Dispersion and Absorber Bounds](nonlocal_optics)
//! 27. [The Casimir Force Model](casimir_vacuum)
//! 28. [Quark-Gluon Plasma Scaling](qgp_scaling_laws)
//! 29. [Rendering Black Hole Spacetimes](topological_rendering)
//! 30. [Integral Octonions and the E8 Lattice](integral_octonions_e8)
//! 31. [Octonions and Split Octonions](algebraic_wick_rotation)
//! 32. [Non-Geometric Flux and the Cosmological Constant](cosmological_flux)
//! 33. [Dissociative Field Theory](dissociative_field_theory)
//! 34. [The Banach-Tarski Theorem](banach_tarski_resonance)
//! 35. [The Algebras of Dimension 256 and 1024](voudon_global_stabilizer)
//! 36. [The Binary Entropy Bridge](immirzi_derivation_deep)
//! 37. [Icosians, E8 and Quasicrystals](icosian_projection)
//! 38. [Annihilators and the Biss-Dugger-Isaksen Bound](annihilator_dynamics)
//! 39. [Cross-Catalog Synthesis](coupler_manifold_synthesis)
//! 40. [Ricci Flow](ricci_flow_synthesis)
//! 41. [Automorphism Groups of the Tower](symmetry_hierarchy)
//! 42. [Conclusion: What the Evidence Supports](conclusion)

pub mod algebraic_lbm_substrate;
pub mod algebraic_wick_rotation;
pub mod annihilator_dynamics;
pub mod banach_tarski_resonance;
pub mod black_hole_stability;
pub mod book;
pub mod casimir_vacuum;
pub mod cl9_unification;
pub mod conclusion;
pub mod cosmological_flux;
pub mod coupler_manifold_synthesis;
pub mod dissociative_field_theory;
pub mod experimental_synthesis;
pub mod foundations;
pub mod gr_cosmology;
pub mod holographic_area;
pub mod icosian_projection;
pub mod imbalance_derivation;
pub mod immirzi_derivation_deep;
pub mod integral_octonions_e8;
pub mod macquart_cosmology;
pub mod mathematics;
pub mod nanograv_resonance;
pub mod neural_homotopy_surrogate;
pub mod nonlocal_optics;
pub mod optics;
pub mod pathionic_resonance;
pub mod persistent_homology;
pub mod pioneer_transition;
pub mod qec_duality;
pub mod qgp_scaling_laws;
pub mod ricci_flow_synthesis;
pub mod stasheff_homotopy;
pub mod symmetry_hierarchy;
pub mod synthesis;
pub mod tensor_holography;
pub mod theses;
pub mod topological_rendering;
pub mod topology_42;
pub mod viscous_vacuum;
pub mod voudon_global_stabilizer;
pub mod warp_algebra_bridge;
