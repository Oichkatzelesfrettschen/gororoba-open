Home folders of accounts in the lines a pull request adds

The check is crates/repo_root/examples/home_path_check.rs, run by the job home-paths of pr.yml. It began as a shell file
in ci/ (7af5d4ad3 to 6427fe379) and became a standard-library Rust example in 06c9cb597, since AGENTS.md ("Code rules")
bars a new shell file.

Readers and findings
Gemini 4 Neon high, on 7af5d4ad3 (shell form).
1. Compiler flags (-I, -L), lower-case Windows folders and accented names pass. Fixed in 53eaf905a, planted.
2. An option in place of BASE compares the wrong trees and reads clean. Fixed in 53eaf905a, planted.
3. Files that git compares as binary are not read. Boundary: counted on standard error, stated in the header.
4. A site route in quotes that begins at a home folder fails. Boundary: stated in the header; the remedy is one edit.
5. A tab stays after a file name with spaces. Fixed in 53eaf905a, planted.
OpenCode Iceman contributor (free Go row), on 53eaf905a.
6. The header's own sample path fails the check; the hosted job failed on it as well. Fixed in 6427fe379.
7. A home folder below another folder (/srv) passes. Boundary: a longer path is not an account's home folder.
Codex, on 6427fe379.
8. AGENTS.md bars a new shell file. Fixed in 06c9cb597.
Gemini 4 Neon high, on 06c9cb597 (Rust form).
9. An allowed name with a trailing dot or hyphen passes. Fixed in ed28335e0, planted.
10. Local git settings for hunk context and relative paths change line numbers or leave files out. Fixed in ed28335e0.
11. An argument of other bytes than UTF-8 panics. Fixed in ed28335e0: exit 2.
12. A file name that git quotes is printed in its quoted form. Boundary: the line still fails.
13. A name that begins with a dot or a hyphen is not read. Boundary: Linux and macOS account tools refuse such names.
14. A closed output pipe panics. Boundary: the exit status stays nonzero.

Lint: cargo clippy -p repo_root --all-targets --profile validation -- -D warnings ends without a warning on ed28335e0.
Measured: the hosted job took 25 s and 30 s, the compile included.
