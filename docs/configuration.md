# Configuration

Configure `SlugifyOptions`, per-call `SlugifyCallOptions`, resource `Limits`, and Laravel `SLUGIFY_*` environment variables with predictable defaults matching `cocur/slugify` v4.8.0.

## Core options

Every option in `SlugifyOptions` matches PHP's `Cocur\Slugify\Slugify::$options`:

| Option | Builder method | Default | Behaviour |
| --- | --- | --- | --- |
| `separator` | `.separator(...)` | `"-"` | Replacement string inserted for matches of `regexp`. May be multi-character or empty (`""`). |
| `regexp` | `.regexp(...)` | `"/[^A-Za-z0-9]+/"` | PCRE delimited regular expression replaced with `separator`. |
| `lowercase` | `.lowercase(...)` | `true` | Applies Unicode lowercasing (`str::to_lowercase`, matching PHP `mb_strtolower`). |
| `lowercase_after_regexp` | `.lowercase_after_regexp(...)` | `false` | Runs lowercasing after `regexp` replacement instead of before. |
| `trim` | `.trim(...)` | `true` | Removes complete leading and trailing `separator` sequences when `separator` is non-empty. |
| `strip_tags` | `.strip_tags(...)` | `false` | Strips HTML, XML, and PHP tags before transliteration. |
| `rulesets` | `.rulesets(...)` | 21 default languages | Ordered list of rulesets loaded during construction. |

Any option (plus a temporary `ruleset`) can be overridden per call via `SlugifyCallOptions`:

```rust
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError};

fn per_call() -> Result<String, SlugifyError> {
    let slugify = Slugify::new();
    let opts = SlugifyCallOptions::new()
        .separator("_")
        .lowercase(false)
        .trim(false);
    slugify.slugify_with("File Name ", &opts)
}
```

## PCRE regular expressions and bounded execution

The `regexp` option accepts PCRE delimited syntax (`/.../`, `~...~`, `#...#`, or paired brackets `(...)`, `[...]`, `{...}`, `<...>`) with standard modifiers (`i`, `m`, `s`, `x`, `u`). Invalid delimiters, unsupported modifiers (such as `e`), or syntax errors return `SlugifyError::InvalidRegexp`.

Standard patterns without lookarounds or backreferences run on Rust's linear-time `regex` engine with zero backtracking. Patterns that use lookarounds (such as `/(?<=[[:^upper:]])(?=[[:upper:]])/`) or backreferences fall back to `fancy-regex` with explicit compiled size and backtracking limits.

Because Rust's regex engines always operate on UTF-8, `\w` matches Unicode word characters even without `/u`, `$` without `/m` matches only end-of-string (not before a trailing `\n`), and `separator` is inserted literally without `$1` capture expansion.

## Resource limits

`Limits` bounds raw input length before transliteration and regex replacement, regex compilation and backtracking cost, rule count, and `FileRuleProvider` file reads. Note that transliteration and multi-character separators can expand the output beyond `max_input_bytes`, and `FileRuleProvider` follows symlinks inside its configured directory (point it only at a trusted rules directory):

| Limit | Builder method | Default | Error when exceeded |
| --- | --- | --- | --- |
| Input bytes | `.max_input_bytes(...)` | `1_048_576` (1 MiB) | `SlugifyError::InputTooLong` |
| Pattern bytes | `.max_pattern_bytes(...)` | `4_096` (4 KiB) | `SlugifyError::PatternTooLong` |
| Compiled regex bytes | `.max_regex_size_bytes(...)` | `1_048_576` (1 MiB) | `SlugifyError::RegexLimitExceeded` |
| Backtrack steps | `.max_backtrack_steps(...)` | `1_000_000` | `SlugifyError::RegexLimitExceeded` |
| Active rule count | `.max_rules(...)` | `50_000` | `SlugifyError::RuleLimitExceeded` |
| Rule file size | `.max_rule_file_bytes(...)` | `2_097_152` (2 MiB) | `SlugifyError::RuleFileTooLarge` |

```rust
use laravel_rust_slugify::{Limits, Slugify, SlugifyError, SlugifyOptions};

fn bounded() -> Result<String, SlugifyError> {
    let limits = Limits::new()
        .max_input_bytes(16_384)
        .max_backtrack_steps(100_000);
    let slugify = Slugify::with_options_and_limits(SlugifyOptions::new(), limits)?;
    slugify.slugify("Hello World!")
}
```

## Laravel environment variables

When `SlugifyServiceProvider` is registered, `SlugifyConfig` reads these optional environment variables:

| Variable | Type | Default |
| --- | --- | --- |
| `SLUGIFY_SEPARATOR` | string | `"-"` |
| `SLUGIFY_REGEXP` | PCRE string | `"/[^A-Za-z0-9]+/"` |
| `SLUGIFY_LOWERCASE` | bool (`true`/`false`/`1`/`0`/`yes`/`no`/`on`/`off`) | `true` |
| `SLUGIFY_LOWERCASE_AFTER_REGEXP` | bool | `false` |
| `SLUGIFY_TRIM` | bool | `true` |
| `SLUGIFY_STRIP_TAGS` | bool | `false` |
| `SLUGIFY_RULESETS` | comma-separated list | 21 default rulesets |
| `SLUGIFY_MAX_INPUT_BYTES` | positive integer | `1048576` |
| `SLUGIFY_MAX_PATTERN_BYTES` | positive integer | `4096` |
| `SLUGIFY_MAX_REGEX_SIZE_BYTES` | positive integer | `1048576` |
| `SLUGIFY_MAX_BACKTRACK_STEPS` | positive integer | `1000000` |
| `SLUGIFY_MAX_RULES` | positive integer | `50000` |
| `SLUGIFY_MAX_RULE_FILE_BYTES` | positive integer | `2097152` |

You can also adjust `SlugifyConfig` in code via `Application::configure().with_config(...)`:

```rust
use laravel::Application;
use laravel_rust_slugify::{SlugifyConfig, SlugifyServiceProvider};

fn configure_app() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_config(|config, _env| {
            config
                .section_mut::<SlugifyConfig>()
                .set_separator("_")
                .set_rulesets(["default", "french"])
                .set_strip_tags(true);
        })
        .create()
}
```

Invalid boolean strings return `ConfigError::InvalidBool`, zero or unparseable limits return `ConfigError::InvalidLimit`, and invalid regexes or unknown rulesets return `ConfigError::InvalidOptions`.
