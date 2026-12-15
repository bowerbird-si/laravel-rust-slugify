//! PCRE delimited regular expression parser and bounded replacement engine.

use std::sync::{Arc, LazyLock};

use crate::error::SlugifyError;
use crate::limits::Limits;

/// Default regular expression matching non-alphanumeric runs (`"/[^A-Za-z0-9]+/"`).
///
/// PHP equivalent: `Cocur\Slugify\Slugify::LOWERCASE_NUMBERS_DASHES`.
pub const LOWERCASE_NUMBERS_DASHES: &str = "/[^A-Za-z0-9]+/";

static DEFAULT_REGEX: LazyLock<Option<Arc<CompiledRegexp>>> = LazyLock::new(|| {
    regex::Regex::new("[^A-Za-z0-9]+")
        .ok()
        .map(|re| Arc::new(CompiledRegexp::Linear(re)))
});

#[derive(Debug)]
pub(crate) enum CompiledRegexp {
    Linear(regex::Regex),
    Fancy(Box<fancy_regex::Regex>),
}

#[derive(Debug, Default)]
struct PcreFlags {
    case_insensitive: bool,
    multi_line: bool,
    dot_matches_new_line: bool,
    ignore_whitespace: bool,
}

impl PcreFlags {
    fn inline_prefix(&self) -> String {
        let mut flags = String::new();
        if self.case_insensitive {
            flags.push('i');
        }
        if self.multi_line {
            flags.push('m');
        }
        if self.dot_matches_new_line {
            flags.push('s');
        }
        if self.ignore_whitespace {
            flags.push('x');
        }
        if flags.is_empty() {
            String::new()
        } else {
            format!("(?{flags})")
        }
    }
}

fn closing_delimiter(open: char) -> char {
    match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        other => other,
    }
}

const fn is_regex_meta(ch: char) -> bool {
    matches!(
        ch,
        '|' | '.' | '+' | '*' | '?' | '^' | '$' | '(' | ')' | '[' | ']' | '{' | '}' | '\\' | '#'
    )
}

fn parse_pcre(pattern: &str) -> Result<(String, PcreFlags), SlugifyError> {
    let mut chars = pattern.char_indices();
    let Some((_, open)) = chars.next() else {
        return Err(SlugifyError::InvalidRegexp {
            pattern: pattern.to_owned(),
            reason: "regular expression must not be empty".to_owned(),
        });
    };

    if open.is_ascii_alphanumeric() || open == '\\' || open.is_ascii_whitespace() {
        return Err(SlugifyError::InvalidRegexp {
            pattern: pattern.to_owned(),
            reason: format!(
                "invalid PCRE delimiter '{open}'; expected a non-alphanumeric delimiter such as '/'"
            ),
        });
    }

    let close = closing_delimiter(open);
    let paired = open != close;
    let mut depth: usize = 1;
    let mut escaped = false;
    let mut body = String::with_capacity(pattern.len());
    let mut flags_start: Option<usize> = None;

    for (idx, ch) in chars {
        if escaped {
            if (ch == close || (paired && ch == open)) && !is_regex_meta(ch) {
                body.push(ch);
            } else {
                body.push('\\');
                body.push(ch);
            }
            escaped = false;
            continue;
        }

        if ch == '\\' {
            escaped = true;
            continue;
        }

        if paired && ch == open {
            depth += 1;
            body.push(ch);
            continue;
        }

        if ch == close {
            depth -= 1;
            if depth == 0 {
                flags_start = Some(idx + ch.len_utf8());
                break;
            }
            body.push(ch);
            continue;
        }

        body.push(ch);
    }

    let Some(flags_offset) = flags_start else {
        return Err(SlugifyError::InvalidRegexp {
            pattern: pattern.to_owned(),
            reason: format!("missing closing PCRE delimiter '{close}'"),
        });
    };

    let mut flags = PcreFlags::default();
    for flag in pattern[flags_offset..].chars() {
        match flag {
            'i' => flags.case_insensitive = true,
            'm' => flags.multi_line = true,
            's' => flags.dot_matches_new_line = true,
            'x' => flags.ignore_whitespace = true,
            'u' => {
                // Rust regex and fancy-regex already operate on UTF-8 Unicode scalar values.
            }
            other => {
                return Err(SlugifyError::InvalidRegexp {
                    pattern: pattern.to_owned(),
                    reason: format!("unsupported PCRE modifier '{other}'"),
                });
            }
        }
    }

    Ok((body, flags))
}

fn uses_fancy_features(body: &str) -> bool {
    body.contains("(?=")
        || body.contains("(?!")
        || body.contains("(?<=")
        || body.contains("(?<!")
        || has_backreference(body)
}

fn has_backreference(body: &str) -> bool {
    let bytes = body.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'\\' {
            if bytes[i + 1].is_ascii_digit() && bytes[i + 1] != b'0' {
                return true;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    false
}

impl CompiledRegexp {
    pub(crate) fn compile(pattern: &str, limits: &Limits) -> Result<Arc<Self>, SlugifyError> {
        let max_pat = limits.get_max_pattern_bytes();
        if pattern.len() > max_pat {
            return Err(SlugifyError::PatternTooLong {
                len: pattern.len(),
                limit: max_pat,
            });
        }

        if pattern == LOWERCASE_NUMBERS_DASHES
            && limits.get_max_regex_size_bytes() >= 65_536
            && let Some(cached) = DEFAULT_REGEX.as_ref()
        {
            return Ok(Arc::clone(cached));
        }

        let (body, flags) = parse_pcre(pattern)?;
        let size_limit = limits.get_max_regex_size_bytes();

        let mut linear = regex::RegexBuilder::new(&body);
        linear
            .case_insensitive(flags.case_insensitive)
            .multi_line(flags.multi_line)
            .dot_matches_new_line(flags.dot_matches_new_line)
            .ignore_whitespace(flags.ignore_whitespace)
            .size_limit(size_limit)
            .dfa_size_limit(size_limit);

        match linear.build() {
            Ok(re) => Ok(Arc::new(Self::Linear(re))),
            Err(regex::Error::CompiledTooBig(limit)) => Err(SlugifyError::RegexLimitExceeded {
                reason: format!("compiled regular expression exceeded {limit} bytes"),
            }),
            Err(err) => {
                if !uses_fancy_features(&body) {
                    return Err(SlugifyError::InvalidRegexp {
                        pattern: pattern.to_owned(),
                        reason: err.to_string(),
                    });
                }

                let prefixed = format!("{}{}", flags.inline_prefix(), body);
                let mut fancy = fancy_regex::RegexBuilder::new(&prefixed);
                fancy
                    .delegate_size_limit(size_limit)
                    .delegate_dfa_size_limit(size_limit)
                    .backtrack_limit(limits.get_max_backtrack_steps());

                match fancy.build() {
                    Ok(re) => Ok(Arc::new(Self::Fancy(Box::new(re)))),
                    Err(fancy_regex::Error::CompileError(box_err)) => {
                        let msg = box_err.to_string();
                        if msg.contains("CompiledTooBig") || msg.contains("size limit") {
                            Err(SlugifyError::RegexLimitExceeded { reason: msg })
                        } else {
                            Err(SlugifyError::InvalidRegexp {
                                pattern: pattern.to_owned(),
                                reason: msg,
                            })
                        }
                    }
                    Err(other) => Err(SlugifyError::RegexLimitExceeded {
                        reason: other.to_string(),
                    }),
                }
            }
        }
    }

    pub(crate) fn replace_all(&self, haystack: &str, replacement: &str) -> Result<String, SlugifyError> {
        match self {
            Self::Linear(re) => Ok(re
                .replace_all(haystack, regex::NoExpand(replacement))
                .into_owned()),
            Self::Fancy(re) => {
                let mut out = String::with_capacity(haystack.len());
                let mut last_end = 0;
                for m_res in re.find_iter(haystack) {
                    let m = m_res.map_err(|err| SlugifyError::RegexLimitExceeded {
                        reason: err.to_string(),
                    })?;
                    out.push_str(&haystack[last_end..m.start()]);
                    out.push_str(replacement);
                    last_end = m.end();
                }
                out.push_str(&haystack[last_end..]);
                Ok(out)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CompiledRegexp, LOWERCASE_NUMBERS_DASHES};
    use crate::limits::Limits;

    #[test]
    fn compiles_default_and_lookaround_patterns() {
        let limits = Limits::default();
        let default_re = CompiledRegexp::compile(LOWERCASE_NUMBERS_DASHES, &limits).unwrap();
        assert_eq!(default_re.replace_all("a  b!", "-").unwrap(), "a-b-");

        let camel = CompiledRegexp::compile("/(?<=[[:^upper:]])(?=[[:upper:]])/", &limits).unwrap();
        assert_eq!(camel.replace_all("FooBar", "_").unwrap(), "Foo_Bar");

        // Escaped metacharacter delimiter preserves its backslash so `\|` stays literal `|`.
        let pipe = CompiledRegexp::compile(r"|a\|b|", &limits).unwrap();
        assert_eq!(pipe.replace_all("a|b a b", "-").unwrap(), "- a b");

        // Escaped `#` under `x` modifier stays literal `#` instead of starting an extended comment.
        let hash_x = CompiledRegexp::compile(r"#a\#b#x", &limits).unwrap();
        assert_eq!(hash_x.replace_all("a#b a b", "-").unwrap(), "- a b");
    }

    #[test]
    fn rejects_invalid_delimiters_and_modifiers() {
        let limits = Limits::default();
        assert!(CompiledRegexp::compile("no-delimiters", &limits).is_err());
        assert!(CompiledRegexp::compile("/unclosed", &limits).is_err());
        assert!(CompiledRegexp::compile("/abc/e", &limits).is_err());
    }
}
