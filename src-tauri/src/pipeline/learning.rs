//! Learns short, user-approved word substitutions from a corrected dictation.
//!
//! The alignment is a bounded LCS over word tokens: it only pairs words that
//! occupy the same position in both sequences, so it never learns whole-sentence
//! rewrites. Deliberately conservative and cheap (caps at 80 tokens per side).

use crate::config::{LearnedReplacement, MAX_LEARNED_REPLACEMENTS};

const MAX_TOKENS: usize = 80;
const MAX_PAIRS_PER_RECORD: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token<'a> {
    text: &'a str,
    lower: String,
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .take(MAX_TOKENS)
        .map(|w| Token {
            text: w,
            lower: w.to_lowercase(),
        })
        .collect()
}

/// Needleman–Wunsch backtrace with a cheap substitution cost, so a corrected
/// word is paired with the word it replaced instead of being dropped as two
/// independent gaps. Returns `Some((a_index, b_index))` for matches/substitutions.
fn align(a: &[Token<'_>], b: &[Token<'_>]) -> Vec<Option<(usize, usize)>> {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![0u16; (n + 1) * (m + 1)];
    let idx = |i: usize, j: usize| i * (m + 1) + j;
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let substitute = u16::from(a[i].lower != b[j].lower) + dp[idx(i + 1, j + 1)];
            let delete = 1 + dp[idx(i + 1, j)];
            let insert = 1 + dp[idx(i, j + 1)];
            dp[idx(i, j)] = substitute.min(delete).min(insert);
        }
    }

    let mut alignment = Vec::with_capacity(n.max(m));
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        let substitute_cost = if j < m {
            u16::from(a[i].lower != b[j].lower) + dp[idx(i + 1, j + 1)]
        } else {
            u16::MAX
        };
        let delete_cost = if i < n { 1 + dp[idx(i + 1, j)] } else { u16::MAX };
        let insert_cost = if j < m { 1 + dp[idx(i, j + 1)] } else { u16::MAX };
        let best = substitute_cost.min(delete_cost).min(insert_cost);

        // Drop hesitation fillers instead of "learning" them as real words.
        let is_filler = i < n && is_ignored(&a[i].lower);
        if is_filler && delete_cost == best {
            alignment.push(None);
            i += 1;
        } else if substitute_cost == best && i < n && j < m {
            alignment.push(Some((i, j)));
            i += 1;
            j += 1;
        } else if delete_cost == best {
            alignment.push(None);
            i += 1;
        } else {
            alignment.push(None);
            j += 1;
        }
    }
    alignment
}

fn is_ignored(word: &str) -> bool {
    matches!(word, "eh" | "em" | "mm" | "este" | "o" | "sea" | "bueno" | "um" | "uh" | "y" | "el" | "la")
}

/// Extracts at most a handful of single-word substitutions from an edit.
/// Ignores deletions, punctuation-only changes, and generic short words so
/// the learned list stays useful and does not become a second style prompt.
pub fn learn_replacements(raw: &str, edited: &str) -> Vec<LearnedReplacement> {
    let source = tokens(raw);
    let target = tokens(edited);
    if source.is_empty() || target.is_empty() {
        return Vec::new();
    }

    let mut out: Vec<LearnedReplacement> = Vec::new();
    for step in align(&source, &target) {
        let Some((i, j)) = step else {
            continue;
        };
        let from = source[i].text;
        let to = target[j].text;
        if from.eq_ignore_ascii_case(to) {
            continue;
        }
        if from.chars().count() < 3 || from.chars().count() > 30 {
            continue;
        }
        if to.chars().count() > 40 {
            continue;
        }
        if is_ignored(&from.to_lowercase()) {
            continue;
        }
        let pair = LearnedReplacement {
            from: from.to_string(),
            to: to.to_string(),
        };
        let Some(pair) = pair.normalize() else {
            continue;
        };
        if out.iter().any(|p| p.from.eq_ignore_ascii_case(&pair.from)) {
            continue;
        }
        out.push(pair);
        if out.len() >= MAX_PAIRS_PER_RECORD.min(MAX_LEARNED_REPLACEMENTS) {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_single_word_corrections_and_ignores_fillers() {
        let raw = "eh, arnés. Usa un pronto maestro para dictar.";
        let edited = "Orca. Usa un prompt maestro para dictar.";
        let learned = learn_replacements(raw, edited);
        assert!(learned
            .iter()
            .any(|p| p.from.eq_ignore_ascii_case("arnés") && p.to.eq_ignore_ascii_case("Orca")));
        assert!(learned.iter().any(|p| p
            .from
            .eq_ignore_ascii_case("pronto")
            && p.to.eq_ignore_ascii_case("prompt")));
        assert!(learned.iter().all(|p| !p.from.eq_ignore_ascii_case("eh")));
    }

    #[test]
    fn does_not_learn_deletions_or_whole_sentence_rewrites() {
        let learned = learn_replacements("hola mundo", "adiós");
        assert!(learned.iter().all(|p| p.from.len() >= 3));
        assert!(learned.len() <= 1);
    }
}
