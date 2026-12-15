#!/usr/bin/env python3
"""Generate Rust transliteration rule tables from cocur/slugify v4.8.0.

Reads either Resources/rules/*.json (from a git checkout of cocur/slugify) or
src/RuleProvider/DefaultRuleProvider.php (from the Composer dist installed in
conformance/php/vendor/cocur/slugify), verifies default ruleset ordering against
src/Slugify.php, and writes crates/laravel-rust-slugify-core/src/generated.rs
with provenance headers.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

DEFAULT_RULESETS_RE = re.compile(
    r"'rulesets'\s*=>\s*\[(.*?)\]",
    re.DOTALL,
)
STRING_LITERAL_RE = re.compile(r"'([a-z0-9-]+)'")
PHP_INSERT_RE = re.compile(r"/\*INSERT_START\*/(.*)/\*INSERT_END\*/", re.DOTALL)


def rust_string_literal(value: str) -> str:
    """Encode a string as a deterministic Rust double-quoted string literal."""
    out = ['"']
    for ch in value:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20 or ord(ch) == 0x7F:
            out.append(f"\\u{{{ord(ch):x}}}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def rust_const_ident(ruleset_name: str) -> str:
    """Convert a ruleset name like 'portuguese-brazil' into a Rust const identifier."""
    return "RULESET_" + ruleset_name.upper().replace("-", "_")


def load_upstream_meta(repo_root: Path) -> tuple[str, str, str, str]:
    parity = tomllib.loads((repo_root / "parity.toml").read_text(encoding="utf-8"))
    upstream = parity["upstream"]
    return (
        upstream["package"],
        upstream["version"],
        upstream["commit"],
        upstream["license"],
    )


def parse_default_rulesets(slugify_php: Path) -> list[str]:
    text = slugify_php.read_text(encoding="utf-8")
    match = DEFAULT_RULESETS_RE.search(text)
    if not match:
        raise SystemExit(f"could not locate default rulesets array in {slugify_php}")
    block = match.group(1)
    cleaned_lines = [line.split("//", 1)[0] for line in block.splitlines()]
    names = STRING_LITERAL_RE.findall("\n".join(cleaned_lines))
    if not names:
        raise SystemExit(f"parsed empty default rulesets list from {slugify_php}")
    return names


def unescape_php_single_quoted(raw: str) -> str:
    """Unescape a PHP single-quoted string body (only \\\\ and \\' are escapes)."""
    out: list[str] = []
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch == "\\" and i + 1 < n and raw[i + 1] in ("\\", "'"):
            out.append(raw[i + 1])
            i += 2
        else:
            out.append(ch)
            i += 1
    return "".join(out)


def parse_php_var_export_rules(provider_php: Path) -> dict[str, list[tuple[str, str]]]:
    """Parse var_export($rules, true) inside DefaultRuleProvider.php without executing PHP."""
    text = provider_php.read_text(encoding="utf-8")
    match = PHP_INSERT_RE.search(text)
    if not match:
        raise SystemExit(f"could not locate /*INSERT_START*/../*INSERT_END*/ in {provider_php}")
    body = match.group(1)

    rulesets: dict[str, list[tuple[str, str]]] = {}
    current_name: str | None = None
    ruleset_header_re = re.compile(r"^\s*'([a-z0-9-]+)'\s*=>\s*$")
    pair_re = re.compile(r"^\s*'((?:\\.|[^'\\])*)'\s*=>\s*'((?:\\.|[^'\\])*)'\s*,\s*$")

    for line in body.splitlines():
        m_hdr = ruleset_header_re.match(line)
        if m_hdr:
            current_name = m_hdr.group(1)
            rulesets[current_name] = []
            continue
        m_pair = pair_re.match(line)
        if m_pair:
            if current_name is None:
                raise SystemExit(f"rule pair outside ruleset in {provider_php}: {line!r}")
            k = unescape_php_single_quoted(m_pair.group(1))
            v = unescape_php_single_quoted(m_pair.group(2))
            if not k:
                raise SystemExit(f"unexpected empty rule key in ruleset {current_name!r}")
            rulesets[current_name].append((k, v))

    if not rulesets:
        raise SystemExit(f"parsed zero rulesets from {provider_php}")
    return rulesets


def load_rulesets_from_json(rules_dir: Path) -> dict[str, list[tuple[str, str]]]:
    json_files = sorted(rules_dir.glob("*.json"))
    if not json_files:
        raise SystemExit(f"no ruleset JSON files found in {rules_dir}")

    rulesets: dict[str, list[tuple[str, str]]] = {}
    for path in json_files:
        name = path.stem
        data = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(data, dict):
            raise SystemExit(f"expected JSON object in {path}")
        entries: list[tuple[str, str]] = []
        for k, v in data.items():
            if not isinstance(k, str) or not isinstance(v, str):
                raise SystemExit(f"expected string->string rule in {path}: {k!r} => {v!r}")
            if not k:
                raise SystemExit(f"unexpected empty rule key in {path}")
            entries.append((k, v))
        rulesets[name] = entries
    return rulesets


def canonical_rules_sha256(rulesets: dict[str, list[tuple[str, str]]]) -> str:
    """Deterministic SHA-256 over all sorted rulesets (identical for JSON and PHP sources)."""
    payload = {name: rulesets[name] for name in sorted(rulesets.keys())}
    canonical = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    return hashlib.sha256(canonical).hexdigest()


def render_rust(
    *,
    package: str,
    version: str,
    commit: str,
    license_id: str,
    default_rulesets: list[str],
    rulesets: dict[str, list[tuple[str, str]]],
    source_sha256: str,
) -> str:
    for name in default_rulesets:
        if name not in rulesets:
            raise SystemExit(f"default ruleset {name!r} missing from upstream rules")

    names = sorted(rulesets.keys())
    total_rules = sum(len(entries) for entries in rulesets.values())

    lines: list[str] = [
        "// @generated by scripts/sync_upstream_data.py — DO NOT EDIT BY HAND.",
        "//",
        f"// Source: {package} v{version}",
        f"// Commit: {commit}",
        f"// License: {license_id}",
        f"// Rulesets: {len(names)} ({total_rules} total rules)",
        f"// Canonical rules SHA-256: {source_sha256}",
        "// Generator: scripts/sync_upstream_data.py",
        "",
        "/// Pinned upstream package version used to generate these rule tables.",
        f"pub const UPSTREAM_VERSION: &str = {rust_string_literal(version)};",
        "",
        "/// Pinned upstream Git commit SHA used to generate these rule tables.",
        f"pub const UPSTREAM_COMMIT: &str = {rust_string_literal(commit)};",
        "",
        "/// Canonical SHA-256 digest of all pinned upstream ruleset entries.",
        f"pub const UPSTREAM_RULES_SHA256: &str = {rust_string_literal(source_sha256)};",
        "",
        "/// Default rulesets activated by [`crate::Slugify::new`], in upstream precedence order.",
        "///",
        "/// Later rulesets override earlier ones when both define a rule for the same input sequence.",
        "pub const DEFAULT_RULESETS: &[&str] = &[",
    ]
    for name in default_rulesets:
        lines.append(f"    {rust_string_literal(name)},")
    lines.extend(
        [
            "];",
            "",
            "/// All built-in ruleset names in alphabetical order.",
            "pub const RULESET_NAMES: &[&str] = &[",
        ]
    )
    for name in names:
        lines.append(f"    {rust_string_literal(name)},")
    lines.extend(
        [
            "];",
            "",
            "/// Look up the static `(from, to)` transliteration pairs for a built-in ruleset.",
            "#[must_use]",
            "pub(crate) fn ruleset_entries(name: &str) -> Option<&'static [(&'static str, &'static str)]> {",
            "    match name {",
        ]
    )
    for name in names:
        ident = rust_const_ident(name)
        lines.append(f"        {rust_string_literal(name)} => Some({ident}),")
    lines.extend(
        [
            "        _ => None,",
            "    }",
            "}",
            "",
        ]
    )

    for name in names:
        ident = rust_const_ident(name)
        entries = rulesets[name]
        items = [f"({rust_string_literal(src)}, {rust_string_literal(dst)})" for src, dst in entries]
        single_line = f"const {ident}: &[(&str, &str)] = &[{', '.join(items)}];"
        if len(single_line) <= 100:
            lines.append(single_line)
        else:
            lines.append(f"const {ident}: &[(&str, &str)] = &[")
            for item in items:
                lines.append(f"    {item},")
            lines.append("];")
        lines.append("")

    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--source-dir",
        type=Path,
        default=None,
        help="Path to cocur/slugify checkout or Composer package (default: conformance/php/vendor/cocur/slugify)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="Output Rust file path (default: crates/laravel-rust-slugify-core/src/generated.rs)",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify that the generated file is up to date without writing",
    )
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parent.parent
    source_dir = args.source_dir or (repo_root / "conformance" / "php" / "vendor" / "cocur" / "slugify")
    output_path = args.output or (
        repo_root / "crates" / "laravel-rust-slugify-core" / "src" / "generated.rs"
    )

    slugify_php = source_dir / "src" / "Slugify.php"
    if not slugify_php.is_file():
        raise SystemExit(
            f"upstream Slugify.php not found: {slugify_php}\n"
            "Run `composer install` in conformance/php/ or pass --source-dir."
        )

    rules_dir = source_dir / "Resources" / "rules"
    provider_php = source_dir / "src" / "RuleProvider" / "DefaultRuleProvider.php"
    if rules_dir.is_dir():
        rulesets = load_rulesets_from_json(rules_dir)
    elif provider_php.is_file():
        rulesets = parse_php_var_export_rules(provider_php)
    else:
        raise SystemExit(f"neither Resources/rules nor DefaultRuleProvider.php found in {source_dir}")

    package, version, commit, license_id = load_upstream_meta(repo_root)
    default_rulesets = parse_default_rulesets(slugify_php)
    source_sha256 = canonical_rules_sha256(rulesets)

    rendered = render_rust(
        package=package,
        version=version,
        commit=commit,
        license_id=license_id,
        default_rulesets=default_rulesets,
        rulesets=rulesets,
        source_sha256=source_sha256,
    )

    try:
        display_output = str(output_path.relative_to(repo_root))
    except ValueError:
        display_output = str(output_path)

    if args.check:
        if not output_path.exists():
            print(f"error: generated file missing: {output_path}", file=sys.stderr)
            return 1
        existing = output_path.read_text(encoding="utf-8")
        if existing != rendered:
            print(
                f"error: {output_path} is out of date; run scripts/sync_upstream_data.py",
                file=sys.stderr,
            )
            return 1
        print(
            f"ok: {display_output} matches {package} v{version} "
            f"({len(rulesets)} rulesets, sha256={source_sha256[:12]})"
        )
        return 0

    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(rendered, encoding="utf-8")
    print(
        f"wrote {display_output} from {package} v{version} "
        f"({len(rulesets)} rulesets, sha256={source_sha256[:12]})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
