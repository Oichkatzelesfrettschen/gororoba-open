//! # Rendering Black Hole Spacetimes
//!
//! ## Method
//!
//! `gr_core::kerr::trace_null_geodesic` integrates light rays in the Kerr metric, and
//! `shadow_boundary` and `shadow_ray_traced` give the edge of the shadow. `gororoba_optix`
//! is a general interface to the OptiX runtime and holds no metric.
//!
//! ## Registry claims
//!
//! - C-432 (Verified): the critical impact parameters make the radial potential and its
//!   derivative vanish at the photon orbit for four spins.
//! - C-429 (Verified): the shadow at spin 0.99 seen from the equator has the D shape of
//!   Bardeen.
//! - C-980 (Refuted): a pathion theory splits the photon ring of a Kerr black hole.
//!
//! ## Withdrawn
//!
//! - Chromatic aberration as a picture of non-associativity. The traced rays contain no
//!   associator, and general relativity is achromatic for light.
//! - An OpenGL pipeline with a logarithmic radial grid. The repository holds none.
