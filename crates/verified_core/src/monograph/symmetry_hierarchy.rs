//! # Automorphism Groups of the Tower
//!
//! ## Standard results
//!
//! | Algebra | Dimension | Automorphism group over $\mathbb{R}$ |
//! | :--- | :---: | :--- |
//! | Complex numbers | 2 | $\mathbb{Z}/2$ |
//! | Quaternions | 4 | $SO(3)$ |
//! | Octonions | 8 | $G_2$ |
//! | Sedenions | 16 | $G_2 \times S_3$ |
//!
//! Each further doubling keeps the identity component $G_2$ and adds a finite factor $S_3$
//! (Brown 1967; Eakin and Sathaye 1990).
//!
//! ## Registry claims
//!
//! - C-371 (Verified): the computed derivation algebras have dimension 0, 3 and 14 at
//!   dimensions 2, 4 and 8.
//! - C-1466 (Verified): an automorphism of order 3 and an involution of the sedenions satisfy
//!   the relations of $S_3$.
//! - C-1471 (Refuted): the automorphism group of the sedenions is $G_2$ alone.
//! - C-543 (Refuted): legacy tables connect the tower with the Monster group.
//!
//! ## Withdrawn
//!
//! - The groups $PSL(2,7) \times S_4$, $PSL(2,15)$, $E_8 \times E_8$ and the Monster as
//!   automorphism groups of the algebras of dimension 16, 32, 256 and 1024. The table above
//!   holds the proved groups.
//! - Symmetries of data sets predicted from that list.
