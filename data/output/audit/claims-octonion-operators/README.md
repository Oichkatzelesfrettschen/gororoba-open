# Octonion operators and ordered idempotents

## Operator convention

Write A(a,b,x) = (ab)x - a(bx). The product of basis units i and j has
sign s(i,j) and index i XOR j. The historical experiment subtracts left
multiplication by the commutator from the commutator of left multiplications.
Its value is -A(a,b,x) + A(b,a,x). Alternativity reduces this to -2 A(a,b,x)
on octonions. The alternating associator in C-203 and C-224 has the opposite
sign. Both operators span the same space.

C-337 uses [L_a,L_b] + [L_a,R_b] + [R_a,R_b]. On octonions its value is
[[a,b],x] - 3 A(a,b,x). Baez, The Octonions, equation (14), gives the
identity and the surrounding text describes the span. C-1800 preserves
the old operator and the v48 provenance. The archived experiment paths
identify the original claim. The executable evidence lives in
`crates/cd_kernel/tests/octonion_operators.rs`.

## Exact check

Run `cargo test --locked --profile validation -p cd_kernel --test octonion_operators`.
The test compares both formulas on all 512 basis triples. For shift p,
the coefficient d(i) sends i to i XOR p. Each Leibniz equation reads

    s(i,j) d(i XOR j) = s(i XOR p,j) d(i) + s(i,j XOR p) d(j).

Accumulation handles coincident columns. Each constraint matrix has 64 rows
and eight columns. Its rank is eight at zero and six on each nonzero shift.
Each nonzero shift has three unordered imaginary pairs. Their old operators
have rank three and each fails Leibniz. Their new operators satisfy Leibniz
and have rank two. The supports of distinct shifts are disjoint. The total
ranks are 21 and 14, and the latter fills the entire solution space.
Rational elimination suffices because a nonzero integer minor stays nonzero
over the reals. Bilinearity extends the product test to arbitrary inputs.
The test uses the library sign convention for both constructions.

## Registry replay

Start from the canonical database at 129b3b5586c0a9dbd9e9590d408b8b725c20fdeb.
Use `gororoba-db claim transition plan` and then `claim transition apply`
with `--spec` pointing to `operator-transition.toml`. Pass
`--regen-toml false` to apply. The falsifier targets the historical
interpretation. The verified status describes the corrected operator after
the content revisions. Apply `claim correct-content` with each matching spec
in order C-337, C-203, C-224, C-221, C-416. Each spec checks its prestate.
Export and regenerate through the registry guide.

C-221 concerns the standard real tower in the surveyed dimensions.
C-416 covers the standard tower over an ordered field at every level.
The quadratic identity for an idempotent forces either a scalar idempotent
or twice the real part equal to one and zero norm. A sum of squares over
an ordered field vanishes only at zero. In the split complex algebra
j squared equals one and (1+j)/2 gives a nontrivial idempotent of zero norm.
