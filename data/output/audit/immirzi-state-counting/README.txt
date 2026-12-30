Immirzi state counting and the binary entropy bridge

The bridge is gamma(phi) = H(phi)/(pi*sqrt(3)), with H the binary entropy in
nats and phi the share of negative products e_i e_j, i < j, among the
imaginary basis units of a Cayley-Dickson algebra.

Constants. Counting punctures of one spin j gives
gamma_j = ln(2j+1)/(2 pi sqrt(j(j+1))): 0.1273840 at j = 1/2 (Ashtekar, Baez,
Corichi and Krasnov 1998, doi:10.1103/PhysRevLett.80.904) and 0.1236373 at
j = 1 (Dreyer 2003, doi:10.1103/PhysRevLett.90.081301, eq. 17). Counting every
spin solves the sum over k >= 1 of 2 exp(-pi gamma sqrt(k(k+2))) = 1, with
root 0.2375330 (Meissner 2004, doi:10.1088/0264-9381/21/22/015, eqs. 7 and 8).
The weight 2 counts the two signs of a nonzero projection m, with the area
taken at j = |m|. The weight k+1 moves the root to 0.2740669; the paper prints
0.273985635 for that case, below its equation 11.

Census of phi, and the bridge at each value:

  dimension  negative  pairs  phi       gamma
  4          1         3      0.33333   0.11698
  8          9         21     0.42857   0.12550
  16         49        105    0.46667   0.12698
  32         225       465    0.48387   0.12729

C-925 states that every Cayley-Dickson imbalance maps into [0.12, 0.13].
Dimension 4 gives 0.11698, which refutes it. One control bounds the other half
of the claim: H(phi) <= ln(2) for every phi, so the bridge stays at or below
the spin-1/2 value 0.12738 for any input, algebraic or not. The exclusion of
0.23753 therefore carries no information on the algebra.

The census ran in a script that builds the product by the Cayley-Dickson
doubling. The crate test
the_quaternion_density_leaves_the_former_window_of_the_bridge checks the four
densities with the sign function of the library, and
constants_equal_their_defining_formulas checks the constants.

Files: c-859-content.toml, c-860-content.toml and c-928-content.toml restate
three claims through claim correct-content; c-925-transition.toml refutes the
fourth through claim transition apply. e-078-experiment.toml restates the
experiment that evaluates the bridge.
