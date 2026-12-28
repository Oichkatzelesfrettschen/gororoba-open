Order of receiver operations

The T3 brief tests the ratio algebra, sampling unit, filter dependence,
support margins, variance and replication on the diff from 4f48d2edb.
Gemini Neon high reads 2d87d3c29 and raises F1 through F3. Its launcher
flags a new empty configuration file in a sibling checkout. The reviewed
tree and commit stay unchanged. Sonnet high through agy repeats the read
on eb6e98351 and raises F4 through F7. Iceman on the free route reviews
ed8703a68 and reports no additional defect. The acting review reconciles
the claims and checks both favorable and adverse draws.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | The pooled 512-channel mean has standard error about 0.00111 K. Positive noise can push the ratio below 20. | Preserve the recorded sample criterion and use the paired residual to estimate precision. |
| F2 | confirmed | The six injection conditions share a seed within each run. The independent unit is one group of thirty cycles. | Count the four replication contrasts as dependent. |
| F3 | confirmed | The revised report gives both paired means and limits table output to cargo run. | Fixed in eb6e98351. |
| F4 | confirmed | The two means are A and B at a common channel count. | Fixed in ed8703a68. Require positive mean B. |
| F5 | confirmed | The check evaluates all six standardized deviations, both ratios and four shape contrasts after generating all rows. | Fixed in ed8703a68. An adverse draw remains inspectable. |
| F6 | confirmed | At 2.5 MHz the input widths are 0.52, 1.03 and 2.06 km/s. | Fixed in ed8703a68. Limit interpretation to these cases. |
| F7 | confirmed | Fixed signal addition omits a possible variance factor of 1.96 at peak. A nonlinear clipper leaves the direction of the resulting change open. | Fixed scope in ed8703a68. A physical bound remains unsupported. |

Linux, Rust 1.97.0, rand 0.10.1 and rand_distr 0.6.0
cargo test --offline --locked -p data_core --features fits --profile validation --example salsa_cycles --example salsa_recovery
cargo clippy --offline --locked -p data_core --features fits --profile validation --example salsa_cycles --example salsa_recovery --no-deps -- -D warnings

Four tests pass. A release replay in an isolated crate using the same
example and filter reproduces all numbers in the held-out sample on
87942 2000000 48 --check. The sample 100 2 2 --check writes both tables
and exits with failure. The numerical report identifies the assumptions.
