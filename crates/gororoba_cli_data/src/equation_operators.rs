// SPDX-License-Identifier: MIT
//
//! Relation and differential operators of equation text, in symbol and spelled form.

/// Each relation under its canonical spelling, in the order a split tries them.
const RELATIONS: [(&str, &[&str]); 5] = [
    ("<=", &["<=", "≤"]),
    (">=", &[">=", "≥"]),
    ("!=", &["!=", "≠"]),
    ("->", &["->", "→", "↦"]),
    ("=", &["="]),
];

/// Splits `expr` at the first occurrence of its first relation with a nonempty left side and returns
/// the canonical relation with both sides.
pub fn split_relation(expr: &str) -> Option<(&'static str, &str, &str)> {
    RELATIONS.iter().find_map(|(canonical, forms)| {
        forms
            .iter()
            .filter_map(|form| expr.split_once(form))
            .filter(|(lhs, _)| !lhs.trim().is_empty())
            .min_by_key(|(lhs, _)| lhs.len())
            .map(|(lhs, rhs)| (*canonical, lhs, rhs))
    })
}

/// Spells the operator symbols an equation classifier matches by name.
pub fn spell_operators(expr: &str) -> String {
    let mut out = String::with_capacity(expr.len());
    for ch in expr.chars() {
        match ch {
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '≠' => out.push_str("!="),
            '→' | '↦' => out.push_str("->"),
            '∂' => out.push_str("partial"),
            '∇' => out.push_str("nabla"),
            'Δ' | '∆' => out.push_str("Delta"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_split_under_the_canonical_relation() {
        assert_eq!(split_relation("a ≥ b"), Some((">=", "a ", " b")));
        assert_eq!(split_relation("f: x ↦ y"), Some(("->", "f: x ", " y")));
        assert_eq!(split_relation("a <= b = c"), Some(("<=", "a ", " b = c")));
        assert_eq!(split_relation("a ≤ b <= c"), Some(("<=", "a ", " b <= c")));
        assert_eq!(
            split_relation("f: x ↦ y → z"),
            Some(("->", "f: x ", " y → z"))
        );
        assert_eq!(split_relation("= b"), None);
        assert_eq!(split_relation("x ∈ ℝ"), None);
    }

    #[test]
    fn spelling_leaves_membership_and_greek_unchanged() {
        assert_eq!(spell_operators("∂Φ ≠ 0"), "partialΦ != 0");
        assert_eq!(spell_operators("x ∈ S ± 1"), "x ∈ S ± 1");
    }
}
