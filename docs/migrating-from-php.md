# Migrating from PHP

Side-by-side mapping from `cocur/slugify` v4.8.0 in PHP to `laravel-rust-slugify` in Rust, including every deliberate difference and common migration traps.

## Before and after

PHP (`cocur/slugify`):

```php
use Cocur\Slugify\Slugify;

$slugify = new Slugify(['separator' => '_', 'rulesets' => ['default', 'turkish']]);
$slugify->addRule('+', ' plus ');
$slug = $slugify->slugify('Für + Dich');
$alt = $slugify->slugify('Für + Dich', ['ruleset' => 'german', 'separator' => '-']);
```

Rust (`laravel-rust-slugify`):

```rust
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError, SlugifyOptions};

fn example() -> Result<(String, String), SlugifyError> {
    let mut slugify = Slugify::with_options(
        SlugifyOptions::new()
            .separator("_")
            .rulesets(["default", "turkish"]),
    )?;
    slugify.add_rule("+", " plus ")?;

    let slug = slugify.slugify("Für + Dich")?;
    let alt = slugify.slugify_with(
        "Für + Dich",
        &SlugifyCallOptions::new()
            .ruleset("german")
            .separator("-"),
    )?;
    Ok((slug, alt))
}
```

## API and option mapping

| PHP (`cocur/slugify` v4.8.0) | Rust (`laravel-rust-slugify`) |
| --- | --- |
| `new Slugify()` | `Slugify::new()` |
| `new Slugify($options)` | `Slugify::with_options(options)?` |
| `new Slugify($options, $provider)` | `Slugify::with_provider(options, provider)?` |
| `Slugify::create($options)` | `Slugify::create(options)?` |
| `Slugify::LOWERCASE_NUMBERS_DASHES` | `Slugify::LOWERCASE_NUMBERS_DASHES` / `LOWERCASE_NUMBERS_DASHES` |
| `$slugify->slugify($s)` | `slugify.slugify(s)?` |
| `$slugify->slugify($s, '_')` | `slugify.slugify_with_separator(s, "_")?` |
| `$slugify->slugify($s, $opts)` | `slugify.slugify_with(s, &opts)?` |
| `$slugify->addRule($k, $v)` | `slugify.add_rule(k, v)?` |
| `$slugify->addRules($map)` | `slugify.add_rules(map)?` |
| `$slugify->activateRuleSet($name)` | `slugify.activate_ruleset(name)?` |
| `SlugifyInterface` | `Slugifier` trait |
| `RuleProviderInterface` | `RuleProvider` trait |
| `DefaultRuleProvider` | `DefaultRuleProvider` |
| `FileRuleProvider` | `FileRuleProvider` |
| `Cocur\Slugify\Bridge\Laravel\SlugifyServiceProvider` | `SlugifyServiceProvider` |
| `Cocur\Slugify\Bridge\Laravel\SlugifyFacade` | `SlugifyFacade` |

## Deliberate differences from PHP

- **Resource bounds and path validation (`slugify.bounds`):** PHP does not bound input length, rule count, or `FileRuleProvider` paths. In Rust, `Limits` caps raw input bytes before transliteration and replacement (default 1 MiB; expanded output is not separately capped), pattern bytes (4 KiB), compiled regex size (1 MiB), lookaround backtrack steps (1,000,000), active rule count (50,000), and rule file size (2 MiB). `FileRuleProvider` rejects path traversal names (`/`, `\`, `..`, NUL) with `SlugifyError::InvalidRulesetName`, though standard file opens still follow symlinks inside its configured directory (use a trusted directory). Raise limits via `Limits::new()` if your workload processes larger documents.
- **Regex engine and rule-map semantics (`slugify.engine_differences`):** Rust's `regex`/`fancy-regex` engines operate on UTF-8, so `\w` matches Unicode word characters even without `/u` and `$` without `/m` matches only end-of-string rather than before a trailing `\n`. The `separator` is always treated literally (no `$1` capture backreference expansion). Custom rules with numeric string keys (such as `"0"`) stay intact rather than being reindexed by PHP's `array_merge` when merging a per-call ruleset.
- **Non-Laravel PHP framework bridges (`bridge.non_laravel`):** PHP bridges for Symfony, Twig, ZF2, Nette, Latte, Plum, and League do not exist in Rust. Use `laravel-rust-slugify-core` directly in non-Laravel Rust applications or template engines.

## Migration traps

- **Fallible calls instead of exceptions:** Where PHP throws `OutOfBoundsException` for an unknown ruleset or emits a `preg_replace` warning on invalid regexes, Rust returns `Err(SlugifyError::UnknownRuleset { .. })` or `Err(SlugifyError::InvalidRegexp { .. })`.
- **Complete-separator trimming (v4.8.0):** Like `cocur/slugify` v4.8.0, `trim: true` removes complete leading and trailing `separator` sequences, not individual characters. With `separator = "ab"`, `"alpha"` stays `"alpha"` rather than trimming the leading `'a'`.
- **`lowercase_after_regexp` with uppercase separators:** Trimming runs after lowercasing using the configured `separator` verbatim. If `lowercase_after_regexp = true` and `separator = "AB"`, lowercasing turns `"AB"` into `"ab"`, so trimming does not strip leading `"ab"`.
- **Literal separator replacement:** Unlike PHP `preg_replace`, `$` and `\` in `separator` are always treated as literal characters, never as capture backreferences.
