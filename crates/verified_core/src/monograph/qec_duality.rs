//! # The Steane Code and the Fano Plane
//!
//! ## Standard results
//!
//! The Steane `[[7,1,3]]` code takes its $X$ and its $Z$ checks from the classical Hamming
//! code, whose parity-check matrix lists the 7 points of the Fano plane as columns. Each
//! type has 3 independent checks, and the supports of the 7 nonzero checks are the
//! complements of the lines. The automorphism group of the Hamming code is $GL(3,2)$.
//!
//! ## Registry claims
//!
//! - C-444 (Verified): the 7 box-kites correspond to the 7 points of $PG(2,2)$.
//! - C-1780 (Verified): $GL(3,2) \cong PSL(2,7)$ has order 168.
//! - C-004 (Refuted): an explicit action of 168 elements permutes the box-kites as labeled
//!   subgraphs.
//! - C-950 (Refuted): the box-kite graphs give an exact parity-check matrix.
//!
//! Two sets of 7 labels admit a bijection. A code needs commuting checks and a syndrome, and
//! the box-kites supply neither.
//!
//! ## Withdrawn
//!
//! - A vacuum that corrects its own errors, and the electroweak mixing angle as a property
//!   of the sedenions.
