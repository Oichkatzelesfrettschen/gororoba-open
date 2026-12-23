Review of the redaction of connection data
==========================================

Change: thirteen retained web captures lose the client address or cookie,
one page is retired, two manuscripts change their contact, and the ENSO
outlook names its city. Printed tier: T3 (size). Head read: 889453f2.

Readers: agy gemini-4-neon-low and agy claude-sonnet-5-5-high. The free
Savant rows of OpenCode answered "Model unavailable".

Findings and dispositions
1. registry/artifact_source_of_truth.toml lists two old names (both).
   Fixed by hand: the file is no generated export, no database row names
   the paths, and a full rescan would refresh an inventory of 2026-09-02.
2. publisher-cujet.html holds a page token, _csrf (sonnet). Fixed: the
   token is redacted and the receipt counts it.
3. The receipt omits the retired page (sonnet). Fixed: a retired entry.
4. The commit history keeps the removed values (sonnet). Boundary: a
   change of the branch cannot reach them.
5. publisher-cujet.html holds a baiduId of 32 characters (sonnet).
   Boundary: an Internet Archive copy of the page holds the same id, so
   it belongs to the site.
6. 34 captures keep a cf-ray or Ray ID value (both). Boundary: a request
   id names no client.
7. The outlook keeps coordinates (sonnet). Boundary: they are the public
   forecast point of the source URL in the same file.
8. DOC-0147 in an older review names a moved id (sonnet). Boundary: that
   record states the numbering of its own date.
9. The receipt gives the digest of a capture that held an address, and
   such a digest confirms a guessed address (Advisor). Fixed: those rows
   list the retained digest alone.
10. Twenty reports of February 2026 give the digests of 63 captures that
   held an address and have since left the tree (a scan of the commit
   history). Fixed: they give the digests of the redacted bytes. An agy
   delta read of 0c42cadd confirms the four claims and corrects the count.

Hosted Codex round, head ab324d6c, one finding: run the full export target.
Refuted: no control-plane row changes, and line 4 of
registry/markdown_governance.toml admits make registry-governance.
