# Review: the American spelling check

Scope: `ci/check_us_spelling.py` of gororoba-math and the `spelling` job of `ci.yml`. Tier T3. One brief and one pass covered the checker for every
repository that runs it.

## Claims put to the readers

1. The checker reports a British variant exactly when the added lines of prose and source hold it more often than the
   removed lines do.
2. The exemptions (Markdown code, identifiers a source file already holds, the allow list) hide no ordinary authored word.
3. A failure of git or typos, another typos version or a missing base exits 2.
4. `HEAD^1` of a depth-2 checkout is the base branch in a pull-request job.
5. The job reads with a read-only token, holds no secret and installs typos by hash.

## First pass

Readers: `agy` on gemini-4-neon-low (A) and `opencode` on subq-savant-1.4-free (S, source reading only).

| Finding | Reader | Disposition |
|---|---|---|
| The identifier exemption reads words of old comments, and an identifier exempts new comment prose | A, S | Fixed: both sides read the line up to its line comment. Boundary: a docstring is not told apart from code |
| An allow-list phrase matches inside a longer word | A, S | Fixed: whole-word match |
| Fenced code blocks in Markdown count as prose | A, S | Fixed. Boundary: indented blocks, bare URLs, `.rst` and `.tex` code |
| A carried word in another letter case is reported | A, S | Fixed |
| Paths that git quotes are out of scope | S | Fixed |
| typos output that is not JSON ends in a traceback with exit 1 | A | Fixed: exit 2 |
| HEAD may not be the merge commit | S | Fixed: the job requires `HEAD^2` |
| The self-test lacks rename, CRLF, final-newline and quoted-path cases | S | Fixed: 27 cases; 6 of them fail on the first version |
| A tag, not a commit, names one checkout action | A, S | Fixed in the new job |
| The job has no read-only permission | A, S | Refuted: the workflow sets `contents: read` at its top |
| typos may exit 2 without output and read as clean | S | Refuted for the pinned version and fixed arguments: the self-test in the same job requires reports from the same call |
| A change can edit its own allow list | S | Boundary: the diff shows the entry |
| The checkout keeps its token on disk while code of the pull request runs | S | Boundary: the token is read-only and the repository is public |
| A removal in an unread file does not offset an addition in a read one | S | Boundary: the added word is new to prose |

## Advisor

The owner chose no further reader. The Advisor read the head after those fixes, confirmed them and the refutations, and
found no new defect in the checker. It found that a tracked `.py` file breaks this repository's guide, so the job checks out gororoba-math at a commit and runs
the checker from there; the checker finds the repository from its working directory.

A minimum version in place of one release (2026-12-25)

The pin of the spelling job moves to gororoba-math 5726bcf480476887d524174e34f1401db4ddce93. Its check accepts typos
1.44.0 or later and exits 2 on an older or unreadable version; its lock holds typos 1.53.0. This replaces the clause
"another typos version" of the claims above. The two files the job reads were reviewed in gororoba-math
(docs/archive/reviews/us-spelling-gate/record.md there). One reader of this pin, gemini-4-neon-high, confirmed that
the commit is on main of gororoba-math, that both files have the reviewed bytes, that the job reads no other file of
that commit, and that no file here names the former one. It asked for this section.
