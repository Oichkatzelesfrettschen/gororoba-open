// SPDX-License-Identifier: GPL-2.0-or-later
//! Optimistic correction of an insight's title, description and body, retaining the complete prestate.
use super::entity_revisions::refuse_untyped_insight_update;
use super::*;
use serde::{Deserialize, Serialize};
use text_policy::ensure_clean_text;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InsightContentSpec {
    pub insight_id: String,
    pub expected_title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_description: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_body: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

impl ProvenanceStore {
    pub fn parse_insight_content_spec(text: &str) -> Result<InsightContentSpec> {
        toml::from_str(text).context("parse insight content correction")
    }

    /// Correct the title column, its compatibility key, and the description and body, which have no column, in one
    /// transaction. A specification without a body leaves the stored one as it is. The reason envelope retains the
    /// expected and the new values.
    pub fn correct_insight_content(
        &mut self,
        spec: &InsightContentSpec,
        actor: &str,
        reason: &str,
    ) -> Result<Vec<StatusNoteRevision>> {
        let description = spec.description.as_deref();
        for (name, value) in [
            ("insight_id", spec.insight_id.as_str()),
            ("title", spec.title.as_str()),
            ("description", description.unwrap_or("absent")),
            ("body", spec.body.as_deref().unwrap_or("absent")),
            ("actor", actor),
            ("reason", reason),
        ] {
            anyhow::ensure!(!value.trim().is_empty(), "{name} must contain text");
            ensure_clean_text(value, name)?;
        }
        anyhow::ensure!(
            description.is_some() || spec.expected_description.is_none(),
            "a correction keeps the description of {}; state its text",
            spec.insight_id
        );
        anyhow::ensure!(
            spec.body.is_some() == spec.expected_body.is_some(),
            "a correction of the body of {} states the old and the new text",
            spec.insight_id
        );
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        refuse_untyped_insight_update(&transaction, &spec.insight_id)?;
        let (title, compat): (String, String) = transaction
            .query_row(
                "SELECT title,compat_toml_text FROM insights WHERE id=?1",
                [&spec.insight_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .context("read insight content prestate")?;
        let mut document: toml_edit::DocumentMut =
            compat.parse().context("parse insight compatibility body")?;
        let stored = document
            .get("description")
            .and_then(|value| value.as_str())
            .map(str::to_string);
        anyhow::ensure!(
            title == spec.expected_title && stored == spec.expected_description,
            "stale insight content prestate for {}",
            spec.insight_id
        );
        let stored_body = document
            .get("body")
            .and_then(|value| value.as_str())
            .map(str::to_string);
        anyhow::ensure!(
            spec.body.is_none() || stored_body == spec.expected_body,
            "the stored body of {} is absent or differs from the expected text",
            spec.insight_id
        );
        let cached_title = document.get("title").and_then(|value| value.as_str());
        anyhow::ensure!(
            cached_title.is_none_or(|cached| cached == title),
            "the cached title of {} differs from its column",
            spec.insight_id
        );
        if !compat.trim().is_empty() {
            document["title"] = toml_edit::value(&spec.title);
        }
        if let Some(text) = description {
            anyhow::ensure!(
                !compat.trim().is_empty(),
                "{} has no compatibility body to hold a description",
                spec.insight_id
            );
            document["description"] = toml_edit::value(text);
        }
        if let Some(text) = spec.body.as_deref() {
            document["body"] = toml_edit::value(text);
        }
        let envelope = serde_json::to_string(&serde_json::json!({
            "schema": "insight_content_correction_v1", "reason": reason, "spec": spec
        }))?;
        transaction.execute(
            "UPDATE insights SET title=?2,compat_toml_text=?3 WHERE id=?1",
            params![spec.insight_id, spec.title, document.to_string()],
        )?;
        let mut fields = vec![("title", Some(title.as_str()), spec.title.as_str())];
        if let Some(text) = description {
            fields.push(("description", stored.as_deref(), text));
        }
        if let Some(text) = spec.body.as_deref() {
            fields.push(("body", stored_body.as_deref(), text));
        }
        let mut revisions = Vec::new();
        for (field_name, previous, next) in fields {
            let previous_hash = previous.map(sha256_hex);
            let next_hash = sha256_hex(next);
            transaction.execute(
                "INSERT INTO insight_revisions (insight_id,field_name,prev_value_sha256,new_value_sha256,actor,reason,operation,application_id) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![spec.insight_id, field_name, previous_hash, next_hash, actor, envelope,
                    if previous == Some(next) { "touch" } else { "update" }, CLI_APPLICATION_ID],
            )?;
            revisions.push(StatusNoteRevision {
                entity_id: spec.insight_id.clone(),
                field_name: field_name.into(),
                prev_value_sha256: previous_hash,
                new_value_sha256: next_hash,
                actor: actor.into(),
                reason: Some(envelope.clone()),
                revision_id: transaction.last_insert_rowid(),
            });
        }
        transaction.commit()?;
        Ok(revisions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Result<(ProvenanceStore, InsightContentSpec)> {
        let store = ProvenanceStore::open(Path::new(":memory:"))?;
        store.conn.execute("INSERT INTO insights (id,title,status,claim_refs_json,compat_toml_text) VALUES ('I-1','old title','open','[]','description = \"old text\"\nid = \"I-1\"\nextra = 42\ntitle = \"old title\"')", [])?;
        Ok((
            store,
            InsightContentSpec {
                insight_id: "I-1".into(),
                expected_title: "old title".into(),
                expected_description: Some("old text".into()),
                title: "bounded title".into(),
                description: Some("bounded text".into()),
                expected_body: None,
                body: None,
            },
        ))
    }

    #[test]
    fn correction_retains_history_and_exports_both_fields() -> Result<()> {
        let (mut store, spec) = fixture()?;
        assert_eq!(
            ProvenanceStore::parse_insight_content_spec(&toml::to_string(&spec)?)?,
            spec
        );
        let revisions = store.correct_insight_content(&spec, "investigator", "refuted claim")?;
        assert_eq!(revisions.len(), 2);
        let envelope: serde_json::Value =
            serde_json::from_str(revisions[1].reason.as_deref().unwrap())?;
        assert_eq!(envelope["spec"]["expected_description"], "old text");
        let column: String =
            store
                .conn
                .query_row("SELECT title FROM insights WHERE id='I-1'", [], |row| {
                    row.get(0)
                })?;
        assert_eq!(column, spec.title);
        let rendered = store.render_control_plane_compat_outputs()?.insights;
        let exported: toml::Value = toml::from_str(&rendered)?;
        let row = &exported["insight"][0];
        assert_eq!(row["title"].as_str(), Some("bounded title"));
        assert_eq!(row["description"].as_str(), Some("bounded text"));
        assert_eq!(row["extra"].as_integer(), Some(42));
        assert!(
            store
                .correct_insight_content(&spec, "investigator", "stale retry")
                .is_err()
        );
        assert_eq!(store.table_row_count("insight_revisions")?, 2);
        Ok(())
    }

    #[test]
    fn a_kept_title_is_a_touch_and_a_stale_description_is_refused() -> Result<()> {
        let (mut store, mut spec) = fixture()?;
        spec.title = spec.expected_title.clone();
        let mut stale = spec.clone();
        stale.expected_description = Some("text of another day".into());
        // text_policy alone refuses an emoji and a bidirectional override
        for character in ['\u{1F600}', '\u{202E}'] {
            let mut unclean = spec.clone();
            unclean.description = Some(format!("new text {character}"));
            let refused = store
                .correct_insight_content(&unclean, "investigator", "unclean text")
                .unwrap_err();
            assert!(format!("{refused:#}").contains("emoji or control character"));
        }
        for refused in [
            store.correct_insight_content(&stale, "investigator", "stale description"),
            store.correct_insight_content(&spec, " ", "no actor"),
            store.correct_insight_content(&spec, "investigator", ""),
        ] {
            assert!(refused.is_err());
        }
        store.correct_insight_content(&spec, "investigator", "description alone")?;
        let operations: Vec<(String, String)> = store
            .conn
            .prepare("SELECT field_name,operation FROM insight_revisions ORDER BY rowid")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        assert_eq!(
            operations,
            [
                ("title".into(), "touch".into()),
                ("description".into(), "update".into())
            ]
        );
        Ok(())
    }

    #[test]
    fn correction_refuses_a_cached_title_that_left_its_column() -> Result<()> {
        let (mut store, spec) = fixture()?;
        store.conn.execute(
            "UPDATE insights SET compat_toml_text=replace(compat_toml_text,'old title','third title')",
            [],
        )?;
        let refused = store
            .correct_insight_content(&spec, "investigator", "refuted claim")
            .unwrap_err();
        assert!(refused.to_string().contains("cached title"));
        assert_eq!(store.table_row_count("insight_revisions")?, 0);
        Ok(())
    }

    #[test]
    fn correction_refuses_a_dropped_description() -> Result<()> {
        let (mut store, mut spec) = fixture()?;
        spec.description = None;
        assert!(
            store
                .correct_insight_content(&spec, "investigator", "title alone")
                .is_err()
        );
        assert_eq!(store.table_row_count("insight_revisions")?, 0);
        Ok(())
    }

    #[test]
    fn correction_refuses_an_insight_with_a_typed_admission() -> Result<()> {
        let (mut store, spec) = fixture()?;
        store
            .conn
            .pragma_update(None, "ignore_check_constraints", "ON")?;
        let columns: Vec<String> = store
            .conn
            .prepare(
                "SELECT name FROM pragma_table_info('insight_evidence') WHERE name<>'insight_id'",
            )?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        store.conn.execute(
            &format!(
                "INSERT INTO insight_evidence (insight_id{}) VALUES ('I-1'{})",
                columns.iter().map(|c| format!(",{c}")).collect::<String>(),
                ",'{}'".repeat(columns.len())
            ),
            [],
        )?;
        let refused = store
            .correct_insight_content(&spec, "investigator", "untyped edit")
            .unwrap_err();
        assert!(refused.to_string().contains("typed admission"));
        Ok(())
    }

    #[test]
    fn a_body_changes_only_against_its_stored_text() -> Result<()> {
        let (mut store, mut spec) = fixture()?;
        store.conn.execute(
            "UPDATE insights SET compat_toml_text='body = \"old body\"\n'||compat_toml_text",
            [],
        )?;
        for (expected, body) in [
            (None, Some("new body")),
            (Some("old body"), None),
            (Some("another body"), Some("new body")),
        ] {
            spec.expected_body = expected.map(str::to_string);
            spec.body = body.map(str::to_string);
            assert!(
                store
                    .correct_insight_content(&spec, "investigator", "refused body")
                    .is_err()
            );
        }
        assert_eq!(store.table_row_count("insight_revisions")?, 0);
        spec.expected_body = Some("old body".into());
        let revisions = store.correct_insight_content(&spec, "investigator", "corrected body")?;
        assert_eq!(revisions[2].field_name, "body");
        let exported: toml::Value =
            toml::from_str(&store.render_control_plane_compat_outputs()?.insights)?;
        assert_eq!(exported["insight"][0]["body"].as_str(), Some("new body"));
        Ok(())
    }
}
