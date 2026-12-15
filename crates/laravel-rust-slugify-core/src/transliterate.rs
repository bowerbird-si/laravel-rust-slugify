//! Single-pass, leftmost-longest transliterator matching PHP `strtr($string, $rules)`.

use std::sync::{Arc, LazyLock};

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};

use crate::error::SlugifyError;
use crate::generated::{DEFAULT_RULESETS, ruleset_entries};
use crate::provider::RuleMap;

#[derive(Debug)]
pub(crate) struct Transliterator {
    automaton: Option<AhoCorasick>,
    replacements: Vec<String>,
}

static DEFAULT_TRANSLITERATOR: LazyLock<(RuleMap, Arc<Transliterator>)> = LazyLock::new(|| {
    let mut rules = RuleMap::new();
    for &ruleset in DEFAULT_RULESETS {
        if let Some(entries) = ruleset_entries(ruleset) {
            for &(from, to) in entries {
                rules.insert(from.to_owned(), to.to_owned());
            }
        }
    }
    let translit = Transliterator::build(&rules).unwrap_or_else(|_| Transliterator {
        automaton: None,
        replacements: Vec::new(),
    });
    (rules, Arc::new(translit))
});

pub(crate) fn default_rules_and_transliterator() -> (RuleMap, Arc<Transliterator>) {
    let (rules, translit) = &*DEFAULT_TRANSLITERATOR;
    (rules.clone(), Arc::clone(translit))
}

impl Transliterator {
    pub(crate) fn build(rules: &RuleMap) -> Result<Self, SlugifyError> {
        if rules.is_empty() {
            return Ok(Self {
                automaton: None,
                replacements: Vec::new(),
            });
        }

        let mut patterns = Vec::with_capacity(rules.len());
        let mut replacements = Vec::with_capacity(rules.len());
        for (from, to) in rules {
            if from.is_empty() {
                continue;
            }
            patterns.push(from.as_str());
            replacements.push(to.clone());
        }

        if patterns.is_empty() {
            return Ok(Self {
                automaton: None,
                replacements: Vec::new(),
            });
        }

        let automaton = AhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostLongest)
            .build(&patterns)
            .map_err(|err| SlugifyError::RegexLimitExceeded {
                reason: format!("failed to build transliteration table: {err}"),
            })?;

        Ok(Self {
            automaton: Some(automaton),
            replacements,
        })
    }

    pub(crate) fn apply(&self, input: &str) -> String {
        let Some(ac) = self.automaton.as_ref() else {
            return input.to_owned();
        };
        ac.replace_all(input, &self.replacements)
    }
}

#[cfg(test)]
mod tests {
    use super::Transliterator;
    use crate::provider::RuleMap;

    #[test]
    fn longest_match_first_and_single_pass() {
        let mut rules = RuleMap::new();
        rules.insert("a".into(), "one".into());
        rules.insert("ab".into(), "two".into());
        rules.insert("abc".into(), "three".into());
        let t = Transliterator::build(&rules).unwrap();
        assert_eq!(t.apply("abc ab a"), "three two one");

        let mut non_recursive = RuleMap::new();
        non_recursive.insert("a".into(), "b".into());
        non_recursive.insert("b".into(), "c".into());
        let t2 = Transliterator::build(&non_recursive).unwrap();
        assert_eq!(t2.apply("ab"), "bc");
    }
}
