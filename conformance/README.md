# Conformance oracle

This directory holds the pinned PHP oracle for `laravel-rust-slugify` (and its tandem Go port).

- `php/`: Composer project pinning `cocur/slugify` `v4.8.0` alongside `illuminate/container` and `illuminate/support`.
- `cases/`: Deterministic JSON inputs grouped by feature (`default.json`, `options.json`, `rulesets.json`, `custom_rules.json`, `laravel.json`).
- `fixtures/`: PHP's generated outputs, committed with provenance (`generated_by` in every file plus `manifest.json`). Never edit these by hand.
- `generate.sh`: Runs `composer install` and `php generate.php` inside the pinned container image (`scripts/kit parity regenerate`).

## Fixture count rule

`[fixtures] count` in `parity.toml` equals the sum of the `cases` array lengths across all fixture files listed in `conformance/fixtures/manifest.json` (`total_cases`).

## Regenerating and verifying

```sh
scripts/kit parity regenerate
scripts/kit parity check
```
