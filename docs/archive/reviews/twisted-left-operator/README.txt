Review record: cd_kernel: twisted-dyadic left operator for repeated L_y application

Pull request 379, branch cd_kernel/twisted-left-operator, against main 41dfdde7.
Tier T3 (workspace/review_tier.py: 361 changed lines and two files on the
first head). The first pass reads head 235d9cb2: agy (gemini-4-neon-low) and
opencode (opencode/subq-savant-1.4-free, high) on one brief. Savant could
not read paths outside the worktree, so its A5-612 verdict stayed open. At
T3 the owner chose one further reader, the free vibe route (GLM 5.3 Flash,
Mistral hosted), which read the resolved head e60220cf with the first-pass
dispositions. After the owner asked for a route that beats the dense
product, a second agy (gemini-4-neon-low) pass read the delta
e60220cf..bf3021f4 (lane-major apply, three-product doubling, lane-major
bench).

Predictions were recorded before each run. The first, before any timing,
covers the vector-major paths; the second, before the second timing,
covers the lane-major paths and the doubling. Hosted bench-cd-kernel runs
50978976662 (head ccad1964) and 50982913458 (head bf3021f4), ubuntu-24.04 x86
and ubuntu-24.04-arm, minimum of 5 runs, 64 operands and 4096 vectors, at
D = 32:

Check | x86 | arm | Prediction
--- | --- | --- | ---
build 64 matrices of L_y, left_mult_operator / twisted matrix() | 154.971 / 3.575 ms (43x) | 58.155 / 1.292 ms (45x) | (1) at least 5x: holds
apply, vector-major dense / twisted | 3.212 / 6.629 ms (twisted 2.06x slower) | 1.612 / 2.382 ms (1.48x slower) | (2) within 0.5x to 2x: fails on x86
apply, cd_multiply_into / twisted | 52.242 / 6.629 ms (7.9x) | 15.507 / 2.382 ms (6.5x) | (3) at least 2x: holds
apply by coordinate in 64-lane chunks, dense / twisted (run 2) | 0.970 / 0.873 ms (1.11x) | 0.842 / 0.619 ms (1.36x) | (4) at least 1.2x: fails on x86
lane-major twisted against vector-major dense of the same run | 0.873 / 1.616 ms (1.85x) | 0.619 / 1.654 ms (2.67x) | (5) faster: holds
three-product doubling at 64D over the 32D schedule | exact on all 4096 basis pairs, 1400 products | same test | (6) holds

Runs drew different x86 hosts (dense vector-major 3.212 ms in run one,
1.616 ms in run two), so ratios compare within a run. Two replicates on head
8ed9d679 (runs 50984052493 and 50984063641) put lane-major dense against
lane-major twisted at D = 32 at 1.416 / 1.142 ms (1.24x) and 1.541 / 1.349 ms
(1.14x) on x86, and 0.844 / 0.619 ms and 0.843 / 0.619 ms (1.36x) on arm.
Across three runs the lane-major twisted path is the fastest variant at
D = 32 on both runners; on x86 its margin over lane-major dense (1.11x to
1.24x) reaches the predicted 1.2x in one run of three, and at 16D on x86 the
order changes between runs (0.257 against 0.238, 0.356 against 0.365, 0.429
against 0.393 ms), so 16D x86 stays undecided. Vector-major application
runs 1.5x to 2.5x slower than the dense product across the runs. Storing the
batch by coordinate is the larger lever: it speeds the dense product itself
1.7x to 2.1x. The owner ruled (2026-12-22) that the path lands for
construction and that a route which beats the dense product be derived; the
lane-major apply is that route at D = 32.

The doubling: anticommuting imaginary units give w p = -p w + 2 p_0 w +
2 w_0 p~ - 2 <p~, w~> e_0, and the conjugation anti-involution gives
p conj(w) = conj(p w) + 2 w_0 p~ + 2 <p~, w~> e_0. With u = c and v = conj(d),
a 2m-dimensional product takes a u, b v and (a + b)(u - v) of dimension m
plus 6m - 4 correction products. Over dense 8D it gives 800 products at 32D;
over the stored 16D schedule, 416 at 32D, above the stored 404; over the
stored 32D schedule, 1400 at 64D, against 1616 for four 32D sub-products.
These are upper bounds for sign-and-dyadic schedules, not ranks; no source
outside cd_kernel was examined for a prior statement of the step. The
doubling does not help at 32D (416 against the stored 404) and is untimed;
its 64D gain is a multiplication count only.

Finding | Reader | Disposition
--- | --- | ---
Timed outputs could be dead-code eliminated; the build comparison allocated on one side only. | agy | Fixed in ccad1964: black_box on every timed output; both sides allocate a matrix per operand.
"Bitwise equality" overstates the f64 == test. | agy | Fixed: the doc and PR say f64 equality and that a zero's sign can differ.
The eta twist was a multiplication, uncounted. | agy | Fixed in ccad1964: a sign flip.
Skipping zero y_p can flip a zero's sign. | agy, vibe | Fixed: documented; f64 == cannot see it.
The A5-612 test called matrix() on a Vec (E0599). | Savant | Fixed in e60220cf; the lib test target compiles and the A5-612 test passes.
matrix() lacks a needless_range_loop allow. | Savant | Refuted: cargo clippy --all-targets -D warnings passes on that loop.
A zero y_p against an infinite x_q leaves an infinity. | Savant | Refuted: vibe measured mul_into and apply_into in agreement on every placement of one infinity; the doc scopes its contract to finite operands. The intermediate wording "both paths read NaN" overstated (with y = e_q and one infinite x_j, coordinate q ^ j stays infinite, per the Advisor) and was replaced.
Only the cd_multiply_into loop carried a per-row black_box. | vibe | Fixed in bf3021f4.
Claim 1 of the brief ("every y, x") overstates; equality with cd_multiply holds on the dyadic-exact scope. | vibe | Boundary: the doc scopes it; vibe measured apply_into bit-equal to mul_into on general finite inputs.
lane_twist black_boxes each input chunk; lane_dense does not. | agy delta | Boundary: 64 barriers per run on the side predicted to win; the asymmetry works against the result.
Scaling the cached transform by 1/dim underflows a subnormal coefficient of y (y_0 = 2^-1074, x_0 = 1e300 gives 0 against 4.94e-24 from mul), breaking the documented agreement with mul_into. | Codex (hosted round, head a213b44d) | Fixed in ecdf185e: the scale follows the second transform as in mul_into; the regression test fails on the parent and passes after.

The Advisor read last and agreed with every disposition, with the
correction to the non-finite wording above; it required three benchmark
runs before any ratio near 1 is read, and the bounded doubling claim.

The hosted Codex round read head a213b44d and raised one finding, fixed in
ecdf185e; the bench timings predate that change, which moves the 1/dim
product from the cached transform to the output pass (dim multiplications
by a power of two per applied vector).

Validation: GitHub Actions ci.yml on the final head, bench-cd-kernel as
above. The local cargo clippy -p cd_kernel --all-targets -D warnings and the
14 twisted_dyadic and gauss_doubling tests are diagnosis evidence only.
