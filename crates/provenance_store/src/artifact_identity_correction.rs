//! Transactional correction of artifact identities: rekey an artifact whose DOI names no work to the work
//! it cites, or remove an artifact that names no work at all.

use crate::{
    ProvenanceStore,
    artifact_paths::{mark_dry_run_replay, sha256},
};
use anyhow::{Context, Result, bail};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const ACTION: &str = "correct-artifact-identities";

/// Tables whose foreign key to `artifacts` takes no action on delete; a row there is retained evidence,
/// so an artifact it names stays.
const EVIDENCE_TABLES: [&str; 5] = [
    "claim_transition_evidence",
    "claim_transition_successor_evidence",
    "theorem_identity_evidence",
    "artifact_retrieval_observations",
    "source_observations",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactIdentityCorrectionSpec {
    pub schema_version: u32,
    pub correction_key: String,
    pub actor: String,
    pub reason: String,
    #[serde(default)]
    pub rekey: Vec<ArtifactRekey>,
    #[serde(default)]
    pub remove: Vec<ArtifactRemoval>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRekey {
    pub id: String,
    /// Key the artifact must hold now.
    pub expected_key: String,
    pub key: String,
    pub doi: String,
    pub title: String,
    pub citation: String,
    pub canonical_functional_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRemoval {
    pub id: String,
    /// Key the artifact must hold now.
    pub expected_key: String,
    pub reason: String,
}

fn strings(connection: &Connection, sql: &str, id: &str) -> Result<Vec<String>> {
    let mut statement = connection.prepare(sql)?;
    Ok(statement
        .query_map([id], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<_, _>>()?)
}

/// Every row the artifact owns, in a stable order, as retained before-and-after evidence.
fn evidence_row(connection: &Connection, id: &str) -> Result<Value> {
    type ArtifactRow = (
        String,
        String,
        String,
        Option<String>,
        String,
        i64,
        Option<String>,
    );
    let artifact: Option<ArtifactRow> = connection
        .query_row(
            "SELECT key, title, citation, canonical_functional_url, status, minimum_requirement_met, \
             canonical_download_path FROM artifacts WHERE id = ?1",
            [id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                ))
            },
        )
        .optional()?;
    let Some((key, title, citation, url, status, minimum, download)) = artifact else {
        return Ok(json!({"id": id, "present": false}));
    };
    let citations = strings(
        connection,
        "SELECT citation_text || ' | ' || coalesce(doi, '') || ' | ' || coalesce(canonical_url, '') \
         FROM citations WHERE artifact_id = ?1 ORDER BY id",
        id,
    )?;
    Ok(json!({
        "id": id, "present": true, "key": key, "title": title, "citation": citation,
        "canonical_functional_url": url, "status": status, "minimum_requirement_met": minimum,
        "canonical_download_path": download, "citations": citations,
        "paths": strings(connection, "SELECT path || ' ' || relation FROM artifact_paths WHERE artifact_id = ?1 ORDER BY 1", id)?,
        "links": strings(connection, "SELECT url || ' ' || relation FROM artifact_links WHERE artifact_id = ?1 ORDER BY 1", id)?,
        "mirrors": strings(connection, "SELECT url || ' ' || mirror_kind FROM mirror_observations WHERE artifact_id = ?1 ORDER BY 1", id)?,
        "lanes": strings(connection, "SELECT lane_name FROM lane_assignments WHERE artifact_id = ?1 ORDER BY 1", id)?,
        "source_refs": strings(connection, "SELECT source_ref FROM record_sources WHERE entity_kind = 'artifact' AND entity_id = ?1 ORDER BY 1", id)?,
    }))
}

fn host_of(url: &str) -> Result<String> {
    let rest = url
        .strip_prefix("https://")
        .with_context(|| format!("canonical URL {url} must use https"))?;
    let host = rest.split('/').next().unwrap_or_default();
    if host.is_empty() {
        bail!("canonical URL {url} names no host");
    }
    Ok(host.to_owned())
}

/// Refuse an artifact that a no-action evidence table names: its retained rows record the identity as it was.
fn refuse_retained_evidence(connection: &Connection, id: &str) -> Result<()> {
    for table in EVIDENCE_TABLES {
        let held: i64 = connection.query_row(
            &format!("SELECT count(*) FROM {table} WHERE artifact_id = ?1"),
            [id],
            |row| row.get(0),
        )?;
        if held != 0 {
            bail!("artifact {id} is retained evidence in {table}");
        }
    }
    Ok(())
}

/// Delete each named link no artifact or mirror observation still references.
fn drop_orphan_links(connection: &Connection, urls: &BTreeSet<String>) -> Result<Vec<String>> {
    let mut dropped = Vec::new();
    for url in urls {
        let used: i64 = connection.query_row(
            "SELECT (SELECT count(*) FROM artifact_links WHERE url = ?1) \
                  + (SELECT count(*) FROM mirror_observations WHERE url = ?1)",
            [url],
            |row| row.get(0),
        )?;
        if used == 0 && connection.execute("DELETE FROM links WHERE url = ?1", [url])? == 1 {
            dropped.push(url.clone());
        }
    }
    Ok(dropped)
}

impl ProvenanceStore {
    /// Rekey or remove the named artifacts and retain every owned row before and after. `dry_run` runs
    /// every step and rolls the transaction back. A repeated specification under the same key replays
    /// its report once the post-correction state still holds.
    pub fn correct_artifact_identities(
        &mut self,
        spec: &ArtifactIdentityCorrectionSpec,
        dry_run: bool,
    ) -> Result<Value> {
        if spec.schema_version != 1 || (spec.rekey.is_empty() && spec.remove.is_empty()) {
            bail!(
                "identity correction requires schema_version 1 and at least one rekey or removal"
            );
        }
        for (name, value) in [
            ("correction_key", &spec.correction_key),
            ("actor", &spec.actor),
            ("reason", &spec.reason),
        ] {
            if value.trim().is_empty() {
                bail!("{name} must be nonempty");
            }
        }
        let mut ids = BTreeSet::new();
        let mut new_keys = BTreeSet::new();
        for entry in &spec.rekey {
            if entry.id.is_empty() || !ids.insert(entry.id.as_str()) {
                bail!("empty or duplicate artifact ID {}", entry.id);
            }
            if entry.key == entry.expected_key || !new_keys.insert(entry.key.as_str()) {
                bail!("rekey of {} must name a new, distinct key", entry.id);
            }
            if entry.key != format!("doi:{}", entry.doi.to_lowercase()) {
                bail!(
                    "rekey of {}: key must be doi: and the lowercase DOI",
                    entry.id
                );
            }
            for (name, value) in [("title", &entry.title), ("citation", &entry.citation)] {
                if value.trim().is_empty() {
                    bail!("rekey of {}: {name} must be nonempty", entry.id);
                }
            }
            host_of(&entry.canonical_functional_url)?;
        }
        for entry in &spec.remove {
            if entry.id.is_empty() || !ids.insert(entry.id.as_str()) {
                bail!("empty or duplicate artifact ID {}", entry.id);
            }
            if entry.reason.trim().is_empty() {
                bail!("removal of {} needs a reason", entry.id);
            }
        }
        let spec_sha256 = sha256(serde_json::to_vec(spec)?);
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        {
            let mut statement = transaction
                .prepare("SELECT details_json FROM export_runs WHERE action = ?1 ORDER BY id")?;
            let reports = statement.query_map([ACTION], |row| row.get::<_, String>(0))?;
            for report in reports {
                let mut report: Value = serde_json::from_str(&report?)?;
                if report["correction_key"] != spec.correction_key {
                    continue;
                }
                if report["spec_sha256"] != spec_sha256 {
                    bail!("correction key already records a different specification");
                }
                let retained = report["corrections"]
                    .as_array()
                    .context("correction report lacks row evidence")?;
                for evidence in retained {
                    let id = evidence["id"]
                        .as_str()
                        .context("evidence row lacks an ID")?;
                    // A report retains the fields its version recorded; each must still hold.
                    let live = evidence_row(&transaction, id)?;
                    let after = evidence["after"]
                        .as_object()
                        .context("evidence row lacks its after state")?;
                    if after
                        .iter()
                        .any(|(field, value)| live[field.as_str()] != *value)
                    {
                        bail!("post-correction state drift for {id}");
                    }
                }
                mark_dry_run_replay(&mut report, dry_run);
                return Ok(report);
            }
        }
        let mut evidence = Vec::new();
        let mut delta = Vec::new();
        let mut released = BTreeSet::new();
        for entry in &spec.rekey {
            let before = evidence_row(&transaction, &entry.id)?;
            if before["key"] != entry.expected_key.as_str() {
                bail!(
                    "artifact {} does not hold key {}",
                    entry.id,
                    entry.expected_key
                );
            }
            refuse_retained_evidence(&transaction, &entry.id)?;
            let citation_rows: i64 = transaction.query_row(
                "SELECT count(*) FROM citations WHERE artifact_id = ?1",
                [&entry.id],
                |row| row.get(0),
            )?;
            if citation_rows != 1 {
                bail!(
                    "rekey of {} expects one citations row, found {citation_rows}",
                    entry.id
                );
            }
            let taken: i64 = transaction.query_row(
                "SELECT count(*) FROM artifacts WHERE key = ?1",
                [&entry.key],
                |row| row.get(0),
            )?;
            if taken != 0 {
                bail!("key {} already names another artifact", entry.key);
            }
            let old_url: Option<String> = transaction.query_row(
                "SELECT canonical_functional_url FROM artifacts WHERE id = ?1",
                [&entry.id],
                |row| row.get(0),
            )?;
            let url = &entry.canonical_functional_url;
            transaction.execute(
                "UPDATE artifacts SET key = ?2, title = ?3, citation = ?4, canonical_functional_url = ?5 \
                 WHERE id = ?1",
                params![entry.id, entry.key, entry.title, entry.citation, url],
            )?;
            transaction.execute(
                "UPDATE citations SET citation_text = ?2, doi = ?3, canonical_url = ?4 WHERE artifact_id = ?1",
                params![entry.id, entry.citation, entry.doi, url],
            )?;
            transaction.execute(
                "INSERT OR IGNORE INTO links (url, host) VALUES (?1, ?2)",
                params![url, host_of(url)?],
            )?;
            if let Some(old) = old_url.filter(|old| old != url) {
                // A row the artifact already holds under the new URL absorbs its old-URL twin.
                for table in ["artifact_links", "mirror_observations"] {
                    transaction.execute(
                        &format!(
                            "UPDATE OR IGNORE {table} SET url = ?3 WHERE artifact_id = ?1 AND url = ?2"
                        ),
                        params![entry.id, old, url],
                    )?;
                    transaction.execute(
                        &format!("DELETE FROM {table} WHERE artifact_id = ?1 AND url = ?2"),
                        params![entry.id, old],
                    )?;
                }
                released.insert(old);
            }
            delta.push(format!(
                "{}: rekey {} -> {}",
                entry.id, entry.expected_key, entry.key
            ));
            let after = evidence_row(&transaction, &entry.id)?;
            evidence.push(json!({"id": entry.id, "before": before, "after": after}));
        }
        for entry in &spec.remove {
            let before = evidence_row(&transaction, &entry.id)?;
            if before["key"] != entry.expected_key.as_str() {
                bail!(
                    "artifact {} does not hold key {}",
                    entry.id,
                    entry.expected_key
                );
            }
            refuse_retained_evidence(&transaction, &entry.id)?;
            released.extend(strings(
                &transaction,
                "SELECT url FROM artifact_links WHERE artifact_id = ?1 \
                 UNION SELECT url FROM mirror_observations WHERE artifact_id = ?1",
                &entry.id,
            )?);
            for sql in [
                "DELETE FROM citations WHERE artifact_id = ?1",
                "DELETE FROM artifact_links WHERE artifact_id = ?1",
                "DELETE FROM artifact_paths WHERE artifact_id = ?1",
                "DELETE FROM mirror_observations WHERE artifact_id = ?1",
                "DELETE FROM lane_assignments WHERE artifact_id = ?1",
                "DELETE FROM record_sources WHERE entity_kind = 'artifact' AND entity_id = ?1",
                "DELETE FROM artifacts WHERE id = ?1",
            ] {
                transaction.execute(sql, [&entry.id])?;
            }
            delta.push(format!(
                "{}: remove {} ({})",
                entry.id, entry.expected_key, entry.reason
            ));
            let after = evidence_row(&transaction, &entry.id)?;
            evidence.push(json!({"id": entry.id, "before": before, "after": after}));
        }
        for url in drop_orphan_links(&transaction, &released)? {
            delta.push(format!("drop unreferenced link {url}"));
        }
        let mut report = json!({"schema_version": 1, "correction_key": spec.correction_key,
            "actor": spec.actor, "reason": spec.reason, "spec_sha256": spec_sha256,
            "spec_hash_encoding": "serde_json serialization of typed specification",
            "spec": spec, "corrections": evidence, "delta": delta});
        if dry_run {
            report["dry_run"] = Value::Bool(true);
            transaction.rollback()?;
            return Ok(report);
        }
        transaction.execute(
            "INSERT INTO export_runs (action, created_at, artifact_count, document_count, details_json) \
             VALUES (?1, ?2, ?3, 0, ?4)",
            params![
                ACTION,
                Utc::now().to_rfc3339(),
                (spec.rekey.len() + spec.remove.len()) as i64,
                serde_json::to_string(&report)?
            ],
        )?;
        transaction.commit()?;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        directory: PathBuf,
        store: ProvenanceStore,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.directory).expect("remove test fixture");
        }
    }

    const OLD: &str = "https://doi.org/10.1/none";

    fn fixture() -> Fixture {
        let directory = std::env::temp_dir().join(format!(
            "identity-correction-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        let store = ProvenanceStore::open(&directory.join("test.sqlite3")).unwrap();
        for (id, key, url) in [
            ("A", "doi:10.1/none", OLD),
            (
                "B",
                "doi:10.13039/501100011033",
                "https://doi.org/10.13039/501100011033",
            ),
            ("C", "doi:10.2/kept", "https://doi.org/10.2/kept"),
        ] {
            let c = &store.conn;
            c.execute(
                "INSERT INTO artifacts VALUES (?1, ?2, 'title', 'citation', 'citation_only_no_link', 0, ?3, NULL)",
                params![id, key, url],
            )
            .unwrap();
            c.execute("INSERT INTO links VALUES (?1, 'doi.org')", [url])
                .unwrap();
            c.execute(
                "INSERT INTO artifact_links VALUES (?1, ?2, 'all_links')",
                params![id, url],
            )
            .unwrap();
            c.execute(
                "INSERT INTO mirror_observations VALUES (?1, ?2, 'unverified')",
                params![id, url],
            )
            .unwrap();
            c.execute(
                "INSERT INTO lane_assignments VALUES (?1, 'web_references')",
                [id],
            )
            .unwrap();
            c.execute(
                "INSERT INTO citations (artifact_id, citation_text, doi, canonical_url) VALUES (?1, 'cited', ?2, ?3)",
                params![id, key.trim_start_matches("doi:"), url],
            )
            .unwrap();
            c.execute(
                "INSERT INTO record_sources VALUES ('artifact', ?1, 'src')",
                [id],
            )
            .unwrap();
        }
        Fixture { directory, store }
    }

    fn spec() -> ArtifactIdentityCorrectionSpec {
        ArtifactIdentityCorrectionSpec {
            schema_version: 1,
            correction_key: "identity-test".into(),
            actor: "test".into(),
            reason: "the DOIs name no work".into(),
            rekey: vec![ArtifactRekey {
                id: "A".into(),
                expected_key: "doi:10.1/none".into(),
                key: "doi:10.3/real".into(),
                doi: "10.3/Real".into(),
                title: "Real work".into(),
                citation: "Author (1995). Real work.".into(),
                canonical_functional_url: "https://doi.org/10.3/Real".into(),
            }],
            remove: vec![ArtifactRemoval {
                id: "B".into(),
                expected_key: "doi:10.13039/501100011033".into(),
                reason: "a Funder Registry identifier".into(),
            }],
        }
    }

    fn count(fixture: &Fixture, sql: &str) -> i64 {
        fixture
            .store
            .conn
            .query_row(sql, [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn rekeys_and_removes_with_every_owned_row() {
        let mut fixture = fixture();
        let report = fixture
            .store
            .correct_artifact_identities(&spec(), false)
            .unwrap();
        assert_eq!(report["corrections"].as_array().unwrap().len(), 2);
        let (key, url): (String, String) = fixture
            .store
            .conn
            .query_row(
                "SELECT key, canonical_functional_url FROM artifacts WHERE id = 'A'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            (key.as_str(), url.as_str()),
            ("doi:10.3/real", "https://doi.org/10.3/Real")
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM citations WHERE artifact_id = 'A' AND doi = '10.3/Real'"
            ),
            1
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM artifact_links WHERE url = 'https://doi.org/10.3/Real'"
            ),
            1
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM mirror_observations WHERE url = 'https://doi.org/10.3/Real'"
            ),
            1
        );
        assert_eq!(
            count(&fixture, "SELECT count(*) FROM artifacts WHERE id = 'B'"),
            0
        );
        for table in [
            "citations",
            "artifact_links",
            "mirror_observations",
            "lane_assignments",
        ] {
            assert_eq!(
                count(
                    &fixture,
                    &format!("SELECT count(*) FROM {table} WHERE artifact_id = 'B'")
                ),
                0
            );
        }
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM record_sources WHERE entity_id = 'B'"
            ),
            0
        );
        assert_eq!(
            count(
                &fixture,
                &format!(
                    "SELECT count(*) FROM links WHERE url IN ('{OLD}', 'https://doi.org/10.13039/501100011033')"
                )
            ),
            0
        );
        assert_eq!(
            count(&fixture, "SELECT count(*) FROM artifacts WHERE id = 'C'"),
            1
        );
        assert_eq!(count(&fixture, "SELECT count(*) FROM export_runs"), 1);
        let replay = fixture
            .store
            .correct_artifact_identities(&spec(), false)
            .unwrap();
        assert_eq!(replay["spec_sha256"], report["spec_sha256"]);
        assert_eq!(count(&fixture, "SELECT count(*) FROM export_runs"), 1);
    }

    #[test]
    fn dry_run_leaves_the_database_unchanged() {
        let mut fixture = fixture();
        let report = fixture
            .store
            .correct_artifact_identities(&spec(), true)
            .unwrap();
        assert_eq!(report["dry_run"], true);
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM artifacts WHERE key = 'doi:10.1/none'"
            ),
            1
        );
        assert_eq!(
            count(&fixture, "SELECT count(*) FROM artifacts WHERE id = 'B'"),
            1
        );
        assert_eq!(count(&fixture, "SELECT count(*) FROM export_runs"), 0);
    }

    #[test]
    fn refuses_stale_taken_and_mismatched_keys() {
        let mut fixture = fixture();
        let mut stale = spec();
        stale.rekey[0].expected_key = "doi:10.9/other".into();
        assert!(
            fixture
                .store
                .correct_artifact_identities(&stale, false)
                .is_err()
        );
        let mut taken = spec();
        taken.rekey[0].key = "doi:10.2/kept".into();
        taken.rekey[0].doi = "10.2/kept".into();
        assert!(
            fixture
                .store
                .correct_artifact_identities(&taken, false)
                .is_err()
        );
        let mut mismatched = spec();
        mismatched.rekey[0].doi = "10.4/else".into();
        assert!(
            fixture
                .store
                .correct_artifact_identities(&mismatched, false)
                .is_err()
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM artifacts WHERE key = 'doi:10.1/none'"
            ),
            1
        );
        assert_eq!(count(&fixture, "SELECT count(*) FROM export_runs"), 0);
    }

    #[test]
    fn refuses_artifacts_held_as_retained_evidence() {
        let mut fixture = fixture();
        fixture
            .store
            .conn
            .execute(
                "INSERT INTO source_observations VALUES ('obs', 'src', 'A', 'x', 't', '{}')",
                [],
            )
            .unwrap();
        let rekey = fixture.store.correct_artifact_identities(&spec(), false);
        assert!(rekey.is_err_and(|error| error.to_string().contains("retained evidence")));
        let mut removal = spec();
        removal.rekey.clear();
        removal.remove[0].id = "A".into();
        removal.remove[0].expected_key = "doi:10.1/none".into();
        assert!(
            fixture
                .store
                .correct_artifact_identities(&removal, false)
                .is_err()
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM artifacts WHERE id IN ('A', 'B')"
            ),
            2
        );
        assert_eq!(count(&fixture, "SELECT count(*) FROM export_runs"), 0);
    }

    #[test]
    fn rekey_merges_a_link_already_held_under_the_new_url() {
        let mut fixture = fixture();
        let new = "https://doi.org/10.3/Real";
        let c = &fixture.store.conn;
        c.execute("INSERT INTO links VALUES (?1, 'doi.org')", [new])
            .unwrap();
        c.execute(
            "INSERT INTO artifact_links VALUES ('A', ?1, 'all_links')",
            [new],
        )
        .unwrap();
        c.execute(
            "INSERT INTO mirror_observations VALUES ('A', ?1, 'unverified')",
            [new],
        )
        .unwrap();
        c.execute(
            "INSERT INTO artifact_paths VALUES ('B', 'data/b.pdf', 'downloaded')",
            [],
        )
        .unwrap();
        let report = fixture
            .store
            .correct_artifact_identities(&spec(), false)
            .unwrap();
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM artifact_links WHERE artifact_id = 'A'"
            ),
            1
        );
        assert_eq!(
            count(
                &fixture,
                "SELECT count(*) FROM mirror_observations WHERE artifact_id = 'A'"
            ),
            1
        );
        assert_eq!(
            count(
                &fixture,
                &format!("SELECT count(*) FROM artifact_links WHERE url = '{OLD}'")
            ),
            0
        );
        let removed = &report["corrections"][1]["before"];
        assert_eq!(removed["paths"][0], "data/b.pdf downloaded");
        assert_eq!(removed["status"], "citation_only_no_link");
    }
}
