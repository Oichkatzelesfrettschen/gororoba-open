# Octonion operators and ordered idempotents

## Operator convention

Write A(a,b,x) = (ab)x - a(bx). The product of basis units i and j has
sign s(i,j) and index i XOR j. The historical experiment subtracts left
multiplication by the commutator from the commutator of left multiplications.
Its value is -A(a,b,x) + A(b,a,x). Alternativity reduces this to -2 A(a,b,x)
on octonions. The alternating associator in C-203 and C-224 has the opposite
sign. Both operators span the same space. In every associative algebra,
including the quaternions, L_a L_b = L_(ab) makes the historical
operator zero. The assertion above dimension eight remains in the
C-337 prestate and awaits separate evidence.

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
and have rank two. Adding the inner operators to the historical
columns leaves their joint rank at three, proving containment per shift.
Every matrix entry has a unique shift p = row XOR column. The total
ranks are 21 and 14, and the latter fills the entire solution space.
Rational elimination suffices because zero integer minors remain zero and
nonzero integer minors stay nonzero over the reals. Bilinearity extends the product test to
arbitrary inputs.
The test uses the library sign convention for both constructions.

## Registry replay

Start from the canonical database at 129b3b5586c0a9dbd9e9590d408b8b725c20fdeb.
Use `gororoba-db claim transition plan` and then `claim transition apply`
with `--spec` pointing to `operator-transition.toml`. Pass
`--regen-toml false` to apply. The falsifier targets the historical
interpretation. The verified status describes the corrected operator after
the content revisions. Apply `claim correct-content` with each matching spec
in order C-337, C-203, C-224, C-221, C-416. Each spec checks its prestate.
Apply the locator corrections locator-221.toml and locator-416.toml
through the same command. Read status-notes.tsv in order, using the
first field as id and the second as note in the following command.

    gororoba-db claim update-status-note --id "$id" --status-note "$note" \
      --actor codex --reason 'Separate revised verification from historical evidence.' \
      --regen-toml false

Export the control plane, then run `make registry-integrity` and
`make registry-build-semantic-atoms`. Run `make registry-build-evidence-provenance`
to refresh derivation steps from the new skeletons. Verify the claim set
with `make registry-verify-semantic-atoms` and `make registry-verify-evidence-provenance`.

C-221 concerns the standard real tower in the surveyed dimensions.
C-416 covers the standard tower over an ordered field at every level.
The quadratic identity for an idempotent forces either a scalar idempotent
or twice the real part equal to one and zero norm. A sum of squares over
an ordered field vanishes only at zero. In the split complex algebra
j squared equals one and (1+j)/2 gives a nontrivial idempotent of zero norm.

## Algebraic proof for C-221 and C-416

Use the usual doubling parameter -1 at every step. Induction starting
with the field shows that x plus its conjugate equals twice its scalar
part times the identity. The product of x with its conjugate equals
the sum of all coordinate squares times the identity. Indeed the
doubling formula for (a,b) times (conjugate(a),-b) has first component
N(a)+N(b) and second component -ba+ba. Distributivity then gives

    x^2 = 2 re(x) x - N(x) 1.

If x is idempotent, (2 re(x) - 1) x = N(x) 1. A nonzero scalar
coefficient forces x to be scalar, and t(t-1)=0 forces t=0 or t=1.
A zero coefficient forces N(x)=0. Over an ordered field this forces
every coordinate to vanish, contradicting 2 re(x)=1. Both zero and
the identity square to themselves. The argument includes each real
level in C-221 and proves C-416 at every level.
