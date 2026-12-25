Review record: integer simple roots and coroots of KacMoodyRootSystem

Tier T2 (workspace review_tier.py). DeepSeek V4.1 Flash (reasoning high) read commit 8ce36ca67 in the opencode seat, with the T3
order of models; Mistral 5 Flash (reasoning high) read the resolved commit 20a048b65 through vibe. The Advisor ruled last.

1. The reflection test passes on a transposed coroot matrix (DeepSeek). Survives: the assertion s_i(alpha_j) = alpha_j - a_ij alpha_i
   was added, and the test was run with the transposed matrix, where it fails at G_2.
2. doubled() checks half-integers and not the range of i32 (DeepSeek, Mistral). Holds as a note: its callers pass coordinates of E_8
   roots, of size at most 1.
3. A bond a_ij a_ji of 2 or of 4 and more has no arm in the test (Mistral). Holds as a note: no matrix of the test has one, and the arm panics.
4. The row convention, the old image 0 of s_i(alpha_i) and the absence of other callers were confirmed by both.
