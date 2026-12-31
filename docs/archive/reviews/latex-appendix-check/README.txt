Review record: registry-verify-mirrors compares the LaTeX appendices with the registry

Subject: the targets registry-verify-mirrors and registry-export-markdown of the Makefile, and registry/AGENTS.md.

Findings, each with its reader and disposition:

- agy (Gemini Helium), opencode (two free readers): registry/AGENTS.md calls the mirror emitter the last step and does not
  name registry-verify-mirrors. Both are corrected.
- opencode: no test proves that the target fails. Run by hand on the workstation: the target passes on the head, and
  with one line added to insights_appendix.tex it exits 2 and names the file.
- agy, opencode: equal bytes on each run rest on the source alone. The validation build and the release build of the
  generator each reproduce the tracked bytes.
- agy, opencode: the generator falls back to the compatibility files when the database is absent. Kept: the database is
  tracked, and the mirror check in front of this one reads it.
- agy: the target directory is not cleared. Kept: the three files are written whole on each run before they are
  compared, as the readers confirm.
- Advisor: no defect found; the digest of the guide in registry/knowledge_sources.toml is read on the hosted check.
- agy: the hosted lanes do not run the target. Stated as residual risk in the pull request.

vibe (Mistral 5 Flash) was not run on this change.
