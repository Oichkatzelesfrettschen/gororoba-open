# Review record: usage blocks that rustdoc accepts

The change moves the usage lines of `paper-fetcher` and `lit-search` into `text` blocks, so `rustdoc::bare_urls` passes under `-D warnings`. Tier T1.

## Readers

| Reader | Commit read | Findings |
|---|---|---|
| agy, gemini-4-neon-low | 048668f0 | 1; its wrapper exits 5 because a concurrent worktree changed the branch-tracking entries of the shared Git configuration, and the tree itself was unchanged |
| opencode, subq-savant-1.4-free (Go), high | 048668f0 | 1, the same; the denied shell left "same two commands" unverified, which the diff settles |

## Findings

| # | Reader | Finding | Disposition |
|---|---|---|---|
| 1 | agy, Savant | `crates/lit_search/src/main.rs:6` holds a quoted bare URL, so the claim that no other doc line fails is false | Fixed in bc1b26d4. The search behind the claim excluded a URL after a quotation mark. The hosted log at beaa7a8a2 lists the `paper-fetcher` error alone; an inference is that `cargo doc` skips a binary that shares its name with its library |

## Checks

`rustdoc --edition=2024 -D warnings` on the module comment of each file: one `bare_urls` error on `main` and none on this branch. A second scan of every tracked Rust source outside `vendor/` and the generated mirrors finds one further line, `crates/data_core/src/catalogs/mms_fetch.rs:128`, which opens a code span that closes on a later line; the hosted log documents that crate without an error.

## Advisor

The Advisor read the diff after both readers and confirmed finding 1 and its disposition.
