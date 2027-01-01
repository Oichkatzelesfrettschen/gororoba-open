//! # Foundations of Non-Associative Geometry
//!
//! ## 1. Cayley-Dickson doubling
//!
//! Let $A$ be an algebra with involution $x \mapsto \bar{x}$. The doubling $A \times A$ has
//! the product
//!
//! $$(a, b)(c, d) = (ac - \gamma \bar{d}b, da + b\bar{c}), \qquad \gamma \in \{-1, 1\}.$$
//!
//! - C-546 (Verified): every doubling with these signs is non-commutative from dimension 4
//!   on.
//!
//! ## 2. Sedenion zero divisors
//!
//! At dimension 16 the norm no longer composes, and $xy = 0$ has solutions with
//! $x, y \ne 0$.
//!
//! - C-003 (Verified): 42 assessors in 7 box-kites organize the primitive zero divisors.
//!
//! ## 3. The ratio of pure to mixed triangles
//!
//! Let $\eta(a,b) = \psi(\mathrm{lo}_a, \mathrm{hi}_b) \oplus \psi(\mathrm{hi}_a, \mathrm{lo}_b)$
//! for an edge of a zero-divisor graph. A triangle is pure when $\eta$ is constant on its
//! edges.
//!
//! - C-520 (Verified): this parity classifies the triangles.
//! - C-570 (Verified): the ratio of pure to mixed triangles is 1:3 at every dimension from
//!   16 to 256, by exhaustive count.
