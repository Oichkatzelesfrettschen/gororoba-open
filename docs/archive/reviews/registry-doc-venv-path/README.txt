Review record: archive-tools venv path in the knowledge sources (gororoba-open #203)

Pull request: gororoba-open #336, branch registry-doc-venv-path.
Local reviewers, both on head aab6222f:
- codex, gpt-daybreak-blue-latest at medium effort (code review).
- agy, gemini-4-neon-medium (red team).
Advisor: the advisor tool, last.

Findings and resolution

1. Claims 1 to 3: regeneration equality, baseline prune and database omission.
   Both reviewers checked them.
   Verdict: no findings.
   The regenerated row matches markdown-registry byte for byte. Path hygiene
   reports 580 offenders against 580 entries. The database holds no row for
   either file.

2. Old digest consumers.
   Verdict: no findings.
   f28951c7 appears nowhere else in the tracked tree, and the line count is
   unchanged.

3. agy 4.1 (important): five per-document mirrors were described as
   retired-source static mirrors:
   - docs_e027_phase2_execution_plan.rs
   - docs_tcmt_synthesis_index.rs
   - reports_convos_claim_candidates.rs
   - reports_repo_inventory.rs
   - reports_repo_structure_audit.rs
   Their headers name registry/docs_root_narratives.toml or
   registry/reports_narratives.toml, and both sources are already clean.
   Verdict: confirmed.
   No make or xtask target regenerates the per-document mirrors. The xtask
   emits only the aggregate narratives mirrors, and mirror immutability
   refuses hand edits. The pull-request body and the #203 comment now
   describe them as stale per-document mirrors of clean live sources. Their
   fix is a regeneration target for the per-document mirrors, which stays
   open on #203.

4. agy 4.2 (important): the E-288 boundary named the wrong pin and missed two
   derived copies.
   Verdict: confirmed.
   execution-planning derives run_command_sha256 from run. The retained pin
   of the executed command is
   data/output/audit/claim-family-evidence-adjudication/experiment-producer-identities.toml.
   The same text appears in registry/experiment_lineage.toml and
   experiments_registry_mirror.rs. #203's first comment had placed E-288 in
   the database group. The body and a new #203 comment now state the
   boundary and its reason: the audit artifact retains the digest of the
   command as executed, and proofs/theories no longer exists in this
   repository.

Advisor verdicts

The Advisor found no issue with claims 1 to 3. It accepted agy 4.1 and 4.2 as
confirmed, with the dispositions above. E-288 stays out of scope, and the
owner can direct a rewrite together with the audit record that pins it.
