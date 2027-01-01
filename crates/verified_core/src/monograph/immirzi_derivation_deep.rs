//! # The Binary Entropy Bridge
//!
//! ## The bridge
//!
//! The bridge replaces the logarithm of the state count in the spin-1/2 formula of loop
//! quantum gravity by the binary entropy of a fraction $\phi$:
//!
//! $$\gamma(\phi) = \frac{H(\phi)}{\pi\sqrt{3}}, \qquad
//! H(\phi) = -\phi\ln\phi - (1-\phi)\ln(1-\phi).$$
//!
//! At $\phi = 3/8$ it gives $0.66156 / 5.4414 = 0.12158$, which lies 1.7% below the value
//! $0.1236$ of Dreyer (2003).
//!
//! ## Registry claims
//!
//! - C-928 (Verified): $\gamma(\phi) \le \ln 2/(\pi\sqrt{3}) = 0.127384$ for every $\phi$.
//! - C-925 (Refuted): the bridge selects a Barbero-Immirzi value.
//!
//! The bridge is an ansatz. It fixes no spectrum of the area operator and gives no black
//! hole entropy. Since $H$ is flat near its maximum, a wide range of $\phi$ lands near
//! 0.12, and a value near 0.1236 distinguishes no $\phi$.
//!
//! ## Withdrawn
//!
//! - The count of 40 triples with 15 non-associative ones as the source of 3/8. The chapter
//!   on signs of the sedenion lines gives the correct count.
//! - A bound of the area quantum by the entropy of non-associative parts.
