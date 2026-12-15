//! Linear-time HTML, XML, and PHP tag stripper matching PHP `strip_tags($string)` behaviour.

/// Strips HTML, XML, and PHP tags from `input` without an allow-list.
///
/// Observable behaviour matches PHP's `strip_tags($string)`:
/// - `<` followed by ASCII whitespace (`' '`, `'\t'`, `'\n'`, `'\r'`, `'\x0b'`, `'\x0c'`) is kept
///   as literal text (for example `a < b`).
/// - `<!-- ... -->` strips until the closing `-->` (ignoring bare `>` inside comments).
/// - `<? ... ?>` strips until the closing `?>` (ignoring bare `>` inside PHP/PI tags).
/// - Regular tags (`<tag ...>`, `</tag>`, `<!DOCTYPE ...>`, `<>`, `<123>`) strip until the
///   closing `>`, respecting single- and double-quoted attribute values.
/// - Unclosed tags, comments, or PHP tags strip through the end of the input.
pub(crate) fn strip_tags(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = Vec::with_capacity(len);
    let mut i = 0;

    while i < len {
        if bytes[i] != b'<' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }

        // Trailing '<' at end of input is stripped as an unclosed tag start?
        // Wait: in PHP `strip_tags("a <")` returns "a <", while `strip_tags("<file")` returns "".
        if i + 1 >= len {
            out.push(b'<');
            break;
        }

        let next = bytes[i + 1];
        if is_php_whitespace(next) {
            out.push(b'<');
            i += 1;
            continue;
        }

        // HTML comment: <!-- ... -->
        if bytes[i..].starts_with(b"<!--") {
            i += 4;
            let mut closed = false;
            while i + 2 < len {
                if bytes[i] == b'-' && bytes[i + 1] == b'-' && bytes[i + 2] == b'>' {
                    i += 3;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                break;
            }
            continue;
        }

        // PHP / processing instruction tag: <? ... ?>
        if next == b'?' {
            i += 2;
            let mut quote: u8 = 0;
            let mut closed = false;
            while i < len {
                let b = bytes[i];
                if quote != 0 {
                    if b == b'\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if b == quote {
                        quote = 0;
                    }
                    i += 1;
                } else if b == b'\'' || b == b'"' {
                    quote = b;
                    i += 1;
                } else if b == b'?' && i + 1 < len && bytes[i + 1] == b'>' {
                    i += 2;
                    closed = true;
                    break;
                } else {
                    i += 1;
                }
            }
            if !closed {
                break;
            }
            continue;
        }

        // Regular HTML/XML tag: <...>
        // Note: PHP treats an unquoted '<' inside a tag as restarting/aborting to EOF if never closed,
        // matching `"a <<b > c"` => `"a "`.
        i += 1;
        let mut quote: u8 = 0;
        let mut nested_lt = false;
        let mut closed = false;
        while i < len {
            let b = bytes[i];
            if quote != 0 {
                if b == quote {
                    quote = 0;
                }
                i += 1;
            } else if b == b'\'' || b == b'"' {
                quote = b;
                i += 1;
            } else if b == b'<' {
                nested_lt = true;
                i += 1;
            } else if b == b'>' {
                i += 1;
                if !nested_lt {
                    closed = true;
                    break;
                }
                // After seeing an unquoted '<' inside a tag (like `<<b > c`), PHP keeps discarding.
            } else {
                i += 1;
            }
        }
        if !closed {
            break;
        }
    }

    // All byte slices pushed into `out` came from UTF-8 boundaries because `<`, `>`, `'`, `"`, `?`,
    // `-`, and ASCII whitespace are single-byte ASCII delimiters that never appear inside a
    // multi-byte UTF-8 sequence.
    String::from_utf8(out).unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned())
}

const fn is_php_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

#[cfg(test)]
mod tests {
    use super::strip_tags;

    #[test]
    fn strips_html_comments_php_and_preserves_math() {
        assert_eq!(
            strip_tags("<p>file</p><!-- foo --> <a href=\"#bar\">name</a>"),
            "file name"
        );
        assert_eq!(strip_tags("<file name"), "");
        assert_eq!(strip_tags("a < b && c > d"), "a < b && c > d");
        assert_eq!(strip_tags("a <b && c > d"), "a  d");
        assert_eq!(strip_tags("Hello <!-- a > b --> World"), "Hello  World");
        assert_eq!(strip_tags("Hello <?php $x = 1 > 0; ?> World"), "Hello  World");
        assert_eq!(
            strip_tags("Hello <a title=\"a > b\">link</a> World"),
            "Hello link World"
        );
        assert_eq!(strip_tags("Hello <> World"), "Hello  World");
        assert_eq!(strip_tags("a <<b > c"), "a ");
        assert_eq!(strip_tags("Hello <\tfoo> World"), "Hello <\tfoo> World");
    }
}
