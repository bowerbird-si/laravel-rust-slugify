# Troubleshooting

Diagnose common `SlugifyError` and `ConfigError` failures, ruleset precedence surprises, PCRE syntax mistakes, and trimming edge cases.

## `SlugifyError::UnknownRuleset`

**Symptom:** Construction, `activate_ruleset`, or `slugify_with` returns `ruleset '<name>' does not exist`.

**Cause:** The requested ruleset name is misspelled, uses uppercase letters, or is not among the 41 built-in rulesets (for example `"dutch"` does not exist as a separate file because Dutch diacritics live in `"default"`).

**Fix:** Check `DefaultRuleProvider::available_rulesets()` or `DefaultRuleProvider::contains(name)` for the exact lowercase name, or supply a custom `RuleProvider` (`FileRuleProvider` or `MemoryRuleProvider`).

## `SlugifyError::InvalidRegexp`

**Symptom:** Constructing `Slugify` or calling `slugify_with` returns `invalid regular expression '...'`.

**Cause:** The pattern omits PCRE delimiters (for example `"[^A-Za-z0-9]+"` instead of `"/[^A-Za-z0-9]+/"`), uses an unsupported PCRE modifier (such as `e`), or has unbalanced brackets or escapes.

**Fix:** Wrap the pattern in PCRE delimiters such as `/.../` or `~...~`, and restrict modifiers to `i`, `m`, `s`, `x`, and `u`.

## `SlugifyError::InputTooLong` or `SlugifyError::RegexLimitExceeded`

**Symptom:** `slugify` fails on a large document or a custom lookaround regex.

**Cause:** The input exceeded `Limits::max_input_bytes` (default 1 MiB), or a custom pattern exceeded `max_regex_size_bytes` (1 MiB) or `max_backtrack_steps` (1,000,000).

**Fix:** Simplify nested quantifiers in custom patterns so they compile on the linear-time `regex` engine, or raise the bound explicitly via `Limits::new().max_input_bytes(...)` / `SLUGIFY_MAX_INPUT_BYTES`.

## `SlugifyError::InvalidRulesetName` with `FileRuleProvider`

**Symptom:** `FileRuleProvider::get_rules` fails with `invalid ruleset name '...'`.

**Cause:** The ruleset name is empty or contains `/`, `\`, `..`, or NUL bytes.

**Fix:** Pass a bare filename stem (such as `"custom"` for `<dir>/custom.json`), not a relative or absolute file path.

## Unexpected transliteration for umlauts or diacritics

**Symptom:** `"für"` slugifies to `"fuer"` instead of `"fur"` even though Turkish is in the default ruleset list.

**Cause:** In `cocur/slugify`'s default list, `german` is loaded after `turkish`, so German rules override Turkish rules for `ä`, `ö`, and `ü`.

**Fix:** Pass an explicit list such as `SlugifyOptions::new().rulesets(["default", "turkish"])`, call `activate_ruleset("turkish")`, or pass `SlugifyCallOptions::new().ruleset("turkish")` for a single call.

## `ConfigError::InvalidBool` or `ConfigError::InvalidLimit` on application boot

**Symptom:** `Application::boot()` fails after adding `SlugifyServiceProvider`.

**Cause:** A `SLUGIFY_*` boolean environment variable contains an unrecognized string (such as `"maybe"`), or a `SLUGIFY_MAX_*` limit is `0` or non-numeric.

**Fix:** Set boolean variables to `true`/`false` (or `1`/`0`) and limit variables to positive integers, or remove the variable to use the default.

## Frequently asked questions

**Why does `bulgarian` turn `"йо"` into `"i-"` instead of `"io"`?**
Upstream `cocur/slugify` v4.8.0 maps `"йо"` to `"iо"` where the second character is Cyrillic `о` (`U+043E`), and PHP `strtr` runs in a single pass so `preg_replace` replaces `о` with `-`. `laravel-rust-slugify` preserves this exact upstream output; use `add_rule("йо", "io")` if you prefer ASCII `io`.

**How do I report a security issue?**
See [SECURITY.md](../SECURITY.md) for private vulnerability reporting instructions.
