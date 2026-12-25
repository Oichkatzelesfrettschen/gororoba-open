Review record: registry: name the proof file alone in three formal_proof cells (gororoba-open pull request 414)

Tier T2. Raw reports stay in ignored files. The change repairs the proofs job of ci.yml, which failed on main on three
paths that pull request 409 had written with a theorem suffix.

Readers: gemini-helium-medium on the first commit (fix first), then opencode-go/iceman-contributor-free and
opencode-go/beam-contributor, both on the resolved head 30a154974 (proceed, no defect).

1. The help text of gororoba-db still offered the suffix (Helium). Survives: fixed in 30a154974.
2. The digest entry of the edited document also changes two derived link fields that the brief left out (Helium). The
   entry is generated; no change.

The Advisor ruled last among the local readers: sound. The hosted Codex round on 30a154974 was clean, and the full ci.yml
run 51752852718 on that head passed, with the proofs job that had failed.
