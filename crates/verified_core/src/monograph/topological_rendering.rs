//! # Rendering Black Hole Spacetimes
//!
//! ## Method
//!
//! `gororoba_optix` and the OpenGL pipeline trace light in black hole metrics. The reference
//! grid has logarithmic radial spacing, which places more lines near the horizon radius
//! $r_s = 2GM/c^2$. The smallest radius is at least $1.01\, r_s$, so that the coordinates stay
//! regular. Chromatic aberration, vignette and film grain are artistic filters applied to the
//! finished image.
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
//! - The aberration filter as a picture of non-associativity. The traced rays contain no
//!   associator, and general relativity is achromatic for light.
