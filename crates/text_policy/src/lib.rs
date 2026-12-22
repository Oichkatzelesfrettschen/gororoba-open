// SPDX-License-Identifier: GPL-2.0-or-later
//
//! Emoji-free UTF-8 text rule.
//!
//! Text holds no emoji, no control character other than tab, newline and
//! carriage return, and no bidirectional override, which reorders the text a
//! reader sees.
//!
//! Greek letters, mathematical symbols, arrows, box drawing and accented names
//! are ordinary text. An emoji is a character with default emoji presentation,
//! a pictograph at U+1F000 or above, or one of the two code points that force
//! emoji rendering (U+FE0F, U+20E3). A symbol whose default presentation is
//! text, such as U+2194 or U+2714, is an emoji only when U+FE0F follows it.

use std::{path::Path, sync::LazyLock};

use regex::Regex;

static EMOJI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[\p{Emoji_Presentation}\x{FE0F}\x{20E3}]|[\x{1F000}-\x{1FAFF}&&\p{Extended_Pictographic}]",
    )
    .expect("valid emoji character class")
});

/// Reports the first character of a text that the rule refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("emoji or control character U+{code_point:04X} in {context}")]
pub struct UncleanText {
    pub code_point: u32,
    pub context: String,
}

/// Returns the first emoji or control character of `text`.
pub fn first_violation(text: &str) -> Option<char> {
    text.chars()
        .find(|&ch| is_refused_control(ch) || is_emoji(ch))
}

fn is_refused_control(ch: char) -> bool {
    (ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
        || matches!(ch, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Reports whether `ch` alone is an emoji.
pub fn is_emoji(ch: char) -> bool {
    !ch.is_ascii() && EMOJI.is_match(ch.encode_utf8(&mut [0; 4]))
}

/// Accepts UTF-8 text without an emoji or a control character other than tab,
/// newline and carriage return; `context` names the text in the error.
pub fn ensure_clean_text(text: &str, context: &str) -> Result<(), UncleanText> {
    match first_violation(text) {
        Some(ch) => Err(UncleanText {
            code_point: ch as u32,
            context: context.to_owned(),
        }),
        None => Ok(()),
    }
}

/// Reports why a registry TOML text is refused.
#[derive(Debug, thiserror::Error)]
pub enum RegistryTextError {
    #[error(transparent)]
    Unclean(#[from] UncleanText),
    #[error("{context} is not TOML: {source}")]
    NotToml {
        context: String,
        source: toml::de::Error,
    },
    #[error("non-ASCII identifier {value:?} under {key:?} in {context}")]
    NonAsciiIdentifier {
        key: String,
        value: String,
        context: String,
    },
}

/// Applies [`ensure_clean_text`] to a TOML text and to each decoded key and
/// string, since an escape can spell a refused character, and requires ASCII in
/// every key and in every string under an identifier key: an id, key, digest,
/// slug, status, path or reference.
pub fn ensure_registry_toml(text: &str, context: &str) -> Result<(), RegistryTextError> {
    ensure_clean_text(text, context)?;
    let table: toml::Table = toml::from_str(text).map_err(|source| RegistryTextError::NotToml {
        context: context.to_owned(),
        source,
    })?;
    check_table(&table, context)
}

/// Applies [`ensure_registry_toml`] to a `.toml` file text and
/// [`ensure_clean_text`] to any other.
pub fn ensure_file_text(path: &Path, text: &str) -> Result<(), RegistryTextError> {
    let context = path.display().to_string();
    if path
        .extension()
        .is_some_and(|extension| extension == "toml")
    {
        ensure_registry_toml(text, &context)
    } else {
        Ok(ensure_clean_text(text, &context)?)
    }
}

fn is_identifier_key(key: &str) -> bool {
    let key = key.strip_suffix("_json").unwrap_or(key);
    matches!(
        key.rsplit('_').next().unwrap_or(key),
        "id" | "ids"
            | "uid"
            | "uids"
            | "uuid"
            | "uuids"
            | "key"
            | "keys"
            | "sha256"
            | "digest"
            | "digests"
            | "hash"
            | "hashes"
            | "fingerprint"
            | "slug"
            | "status"
            | "path"
            | "paths"
            | "ref"
            | "refs"
            | "backing"
    ) || matches!(key, "source_markdown" | "status_token")
}

fn check_table(table: &toml::Table, context: &str) -> Result<(), RegistryTextError> {
    for (key, value) in table {
        ensure_clean_text(key, context)?;
        if !key.is_ascii() {
            return Err(non_ascii_identifier(key, key, context));
        }
        check_value(key, value, context)?;
    }
    Ok(())
}

fn check_value(key: &str, value: &toml::Value, context: &str) -> Result<(), RegistryTextError> {
    match value {
        toml::Value::String(text) => {
            ensure_clean_text(text, context)?;
            if is_identifier_key(key) && !text.is_ascii() {
                return Err(non_ascii_identifier(key, text, context));
            }
            Ok(())
        }
        toml::Value::Array(items) => items
            .iter()
            .try_for_each(|item| check_value(key, item, context)),
        toml::Value::Table(inner) => check_table(inner, context),
        _ => Ok(()),
    }
}

fn non_ascii_identifier(key: &str, value: &str, context: &str) -> RegistryTextError {
    RegistryTextError::NonAsciiIdentifier {
        key: key.to_owned(),
        value: value.to_owned(),
        context: context.to_owned(),
    }
}

/// Rewrites typographic quotes, dashes, ellipses and no-break spaces as plain
/// punctuation, control characters other than tab, newline and carriage return
/// as spaces, and an emoji as `<U+XXXX>`. Every other character passes
/// unchanged, so the result satisfies [`ensure_clean_text`].
pub fn clean_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\n' | '\r' | '\t' => out.push(ch),
            '\u{2018}' | '\u{2019}' => out.push('\''),
            '\u{201C}' | '\u{201D}' => out.push('"'),
            '\u{2010}' | '\u{2011}' | '\u{2013}' => out.push('-'),
            '\u{2014}' => out.push_str("--"),
            '\u{2026}' => out.push_str("..."),
            '\u{00A0}' => out.push(' '),
            _ if is_refused_control(ch) => out.push(' '),
            _ if is_emoji(ch) => out.push_str(&format!("<U+{:04X}>", ch as u32)),
            _ => out.push(ch),
        }
    }
    out
}

/// Shortens `text` to at most `max_chars` characters, ending in `...` when cut.
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mark = &"..."[..max_chars.min(3)];
    let kept: String = text.chars().take(max_chars - mark.len()).collect();
    format!("{kept}{mark}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "\u{03B1}\u{03A9} \u{2200}x \u{2208} \u{211D}, \u{2211} \u{2264} \u{2297}, \u{2192} \u{2194} \u{21A6}, \u{2500}\u{2502}\u{250C}, Erd\u{0151}s, \u{00A9} \u{2605} \u{2713} \u{26A0} \u{2714} \u{2764}, \u{6F22}\u{5B57}";

    #[test]
    fn unicode_text_is_not_emoji() {
        assert_eq!(first_violation(PLAIN), None);
        assert_eq!(ensure_clean_text(PLAIN, "sample"), Ok(()));
        assert_eq!(clean_text(PLAIN), PLAIN);
        assert_eq!(first_violation("#*0123456789"), None);
    }

    #[test]
    fn emoji_and_controls_are_found() {
        for (text, code_point) in [
            ("a \u{1F600}", 0x1F600),
            ("\u{2705}", 0x2705),
            ("\u{274C}", 0x274C),
            ("\u{2B50}", 0x2B50),
            ("\u{231A}", 0x231A),
            ("\u{2728}", 0x2728),
            ("\u{1F56F}", 0x1F56F),
            ("\u{1FAE0}", 0x1FAE0),
            ("\u{1F1FA}\u{1F1F8}", 0x1F1FA),
            ("\u{2764}\u{FE0F}", 0xFE0F),
            ("1\u{20E3}", 0x20E3),
            ("ok\u{009B}31m", 0x9B),
            ("bell\u{0007}", 0x07),
            ("a\u{202E}b", 0x202E),
        ] {
            let found = ensure_clean_text(text, "sample").expect_err("character must be reported");
            assert_eq!(found.code_point, code_point);
            assert_eq!(first_violation(&clean_text(text)), None);
        }
    }

    #[test]
    fn clean_text_makes_punctuation_plain() {
        assert_eq!(
            clean_text("\u{201C}a\u{201D}\u{2014}b\u{2013}c\u{2026}\u{00A0}\u{2019}\u{0007}\n"),
            "\"a\"--b-c... ' \n"
        );
        assert_eq!(clean_text("\u{2705}"), "<U+2705>");
    }

    #[test]
    fn truncation_counts_characters() {
        assert_eq!(truncate_chars("abcd", 2), "..");
        assert_eq!(
            truncate_chars("\u{03BB}\u{03BB}\u{03BB}\u{03BB}", 4),
            "\u{03BB}\u{03BB}\u{03BB}\u{03BB}"
        );
        assert_eq!(
            truncate_chars("\u{03BB}\u{03BB}\u{03BB}\u{03BB}\u{03BB}", 4),
            "\u{03BB}..."
        );
    }

    #[test]
    fn registry_toml_takes_unicode_prose_and_ascii_identifiers() {
        let prose = "[[row]]\nid = 'C-1'\ntitle = 'λ ≤ 1'";
        assert!(ensure_registry_toml(prose, "sample").is_ok());
        for text in [
            "[[row]]\nid = 'C-١٢٣'",
            "[[row]]\nid = \"C-\\U00000661\"",
            "[[row]]\nequation_ids = ['EQA-λ']",
            "[row]\nsource_path = 'docs/λ.md'",
            "[row]\n'λ' = 1",
            "[row]\nsymbol_refs = ['SYM-λ']",
            "[row]\nbinary_digest = 'λ'",
        ] {
            assert!(
                matches!(
                    ensure_registry_toml(text, "sample"),
                    Err(RegistryTextError::NonAsciiIdentifier { .. })
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn registry_toml_checks_decoded_strings() {
        for text in [
            "[row]\ntitle = \"\\U0001F600\"",
            "[row]\nid = \"C-\\U00000007\"",
        ] {
            assert!(
                matches!(
                    ensure_registry_toml(text, "sample"),
                    Err(RegistryTextError::Unclean(_))
                ),
                "{text}"
            );
        }
    }
}
