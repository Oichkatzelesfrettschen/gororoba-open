// SPDX-License-Identifier: GPL-2.0-or-later
//! The cached compatibility body of a claim repeats three columns: status, formal_proof and
//! status_note. Each writer of a column calls `align_claim_compat` in its own transaction, so the
//! copy follows the column, and `align_claim_compat_texts` repairs rows written before that rule.
use super::*;

const MIRRORED: [&str; 3] = ["status", "formal_proof", "status_note"];

/// Bring the three keys of one claim's cached body in line with its columns. An empty body stays
/// empty, since the exporter renders such a row from its columns. Returns the digests of the old
/// and the new body when the row changed.
pub(super) fn align_claim_compat(
    connection: &Connection,
    id: &str,
) -> Result<Option<(String, String)>> {
    let (compat, columns): (String, [Option<String>; 3]) = connection.query_row(
        "SELECT compat_toml_text,status,formal_proof,status_note FROM claims WHERE id=?1",
        [id],
        |row| Ok((row.get(0)?, [row.get(1)?, row.get(2)?, row.get(3)?])),
    )?;
    if compat.trim().is_empty() {
        return Ok(None);
    }
    let mut document: toml_edit::DocumentMut = compat
        .parse()
        .with_context(|| format!("parse compat TOML body of claim {id}"))?;
    let mut changed = false;
    for (key, column) in MIRRORED.iter().zip(&columns) {
        let cached = document.get(key).and_then(|value| value.as_str());
        if cached == column.as_deref() && (column.is_some() || !document.contains_key(key)) {
            continue;
        }
        changed = true;
        match column {
            Some(value) => document[*key] = toml_edit::value(value),
            None => {
                document.remove(key);
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    let aligned = document.to_string();
    connection.execute(
        "UPDATE claims SET compat_toml_text=?2 WHERE id=?1",
        params![id, aligned],
    )?;
    Ok(Some((sha256_hex(&compat), sha256_hex(&aligned))))
}

impl ProvenanceStore {
    /// Align every claim in one transaction with one revision row for each changed body, and
    /// return the changed ids.
    pub fn align_claim_compat_texts(&mut self, actor: &str, reason: &str) -> Result<Vec<String>> {
        anyhow::ensure!(
            !actor.trim().is_empty() && !reason.trim().is_empty(),
            "actor and reason must contain text"
        );
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let ids: Vec<String> = transaction
            .prepare("SELECT id FROM claims ORDER BY id")?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut changed = Vec::new();
        for id in ids {
            if let Some((previous, next)) = align_claim_compat(&transaction, &id)? {
                transaction.execute(
                    "INSERT INTO claim_revisions (claim_id,field_name,prev_value_sha256,new_value_sha256,actor,reason,operation,application_id) VALUES (?1,'compat_toml_text',?2,?3,?4,?5,'update',?6)",
                    params![id, previous, next, actor, reason, CLI_APPLICATION_ID],
                )?;
                changed.push(id);
            }
        }
        transaction.commit()?;
        Ok(changed)
    }

    /// Insert the `links` row of each URL that `artifact_links` names and `links` lacks, and
    /// return those URLs. The URL is the whole identity of a link, so the row is recovered in full.
    pub fn restore_missing_links(&mut self) -> Result<Vec<String>> {
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let missing: Vec<String> = transaction
            .prepare(
                "SELECT DISTINCT url FROM artifact_links
                 WHERE url NOT IN (SELECT url FROM links) ORDER BY url",
            )?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for url in &missing {
            transaction.execute(
                "INSERT INTO links (url, host) VALUES (?1, ?2)",
                params![url, host_for_url(url)],
            )?;
        }
        transaction.commit()?;
        Ok(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cached(store: &ProvenanceStore, id: &str) -> Result<toml::Table> {
        let text: String = store.conn.query_row(
            "SELECT compat_toml_text FROM claims WHERE id=?1",
            [id],
            |row| row.get(0),
        )?;
        Ok(toml::from_str(&text)?)
    }

    fn fixture() -> Result<ProvenanceStore> {
        let store = ProvenanceStore::open(Path::new(":memory:"))?;
        store.conn.execute_batch(
            "INSERT INTO claims (id,statement,status,where_stated,last_verified,status_note,compat_toml_text) VALUES
             ('C-1','s','Refuted','w','','new note','extra = 42\nstatus = \"Verified\"\nstatus_note = \"old note\"'),
             ('C-2','s','Verified','w','',NULL,'status = \"Verified\"\nstatus_note = \"cleared\"'),
             ('C-3','s','Verified','w','',NULL,'status = \"Verified\"'),
             ('C-4','s','Verified','w','','note',''),
             ('C-5','s','Verified','w','',NULL,'status = \"Verified\"\nstatus_note = 42');",
        )?;
        Ok(store)
    }

    #[test]
    fn alignment_repairs_stale_rows_once_and_keeps_the_export() -> Result<()> {
        let mut store = fixture()?;
        let before = store.render_control_plane_compat_outputs()?.claims;
        assert_eq!(
            store.align_claim_compat_texts("worker", "stale copies")?,
            ["C-1", "C-2", "C-5"]
        );
        let first = cached(&store, "C-1")?;
        assert_eq!(first["status"].as_str(), Some("Refuted"));
        assert_eq!(first["status_note"].as_str(), Some("new note"));
        assert_eq!(first["extra"].as_integer(), Some(42));
        for cleared in ["C-2", "C-5"] {
            assert!(!cached(&store, cleared)?.contains_key("status_note"));
        }
        assert!(cached(&store, "C-4")?.is_empty());
        assert_eq!(store.render_control_plane_compat_outputs()?.claims, before);
        assert_eq!(store.table_row_count("claim_revisions")?, 3);
        assert!(store.align_claim_compat_texts(" ", "no actor").is_err());
        assert!(store.align_claim_compat_texts("worker", "").is_err());
        assert!(
            store
                .align_claim_compat_texts("worker", "again")?
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn a_column_update_carries_its_cached_copy() -> Result<()> {
        let mut store = fixture()?;
        store.claim_update_status_note("C-3", "measured", "worker", None)?;
        store.claim_update_formal_proof("C-3", "pending", "worker", None)?;
        let row = cached(&store, "C-3")?;
        assert_eq!(row["status_note"].as_str(), Some("measured"));
        assert_eq!(row["formal_proof"].as_str(), Some("pending"));
        // a touch writes no column and still repairs a stale copy
        store.claim_update_status_note("C-1", "new note", "worker", None)?;
        assert_eq!(cached(&store, "C-1")?["status"].as_str(), Some("Refuted"));
        Ok(())
    }

    #[test]
    fn a_missing_link_is_restored_with_its_host() -> Result<()> {
        let mut store = fixture()?;
        store.conn.execute_batch(
            "PRAGMA foreign_keys=OFF;
             INSERT INTO artifact_links VALUES ('A','https://arxiv.org/abs/math-ph/0012019','all_links');
             PRAGMA foreign_keys=ON;",
        )?;
        assert_eq!(store.restore_missing_links()?.len(), 1);
        let host: Option<String> = store
            .conn
            .query_row("SELECT host FROM links", [], |row| row.get(0))?;
        assert_eq!(host.as_deref(), Some("arxiv.org"));
        assert!(store.restore_missing_links()?.is_empty());
        Ok(())
    }
}
