//! The language reference may not drift from the engine (site/reference.md
//! is the formal definition): every name the catalog knows and every name
//! the evaluator answers to must appear on the page. A builtin added or
//! renamed without updating the reference fails this test. The browsers'
//! hint column is guarded too: every builtin constant needs an English
//! `key-hint-` entry, which the other locales are pinned to by i18n.
//!
//! The name checks are deliberately presence-only: the reference spells
//! names inside signature tables (`gcd(a, b)`), so a substring hit is
//! proof the page knows the name. Signatures are guarded harder, by
//! `every_reference_signature_is_callable_at_its_documented_arity`
//! below: each 10.x signature is probed against the engine, because a
//! page can name the right builtin and still describe the wrong shape
//! (the six stale astronomy rows fixed in 2c47792 all did).
//!
//! Describing behaviour correctly is otherwise the reviewer's job and
//! the examples' job.

use epher_core::{builtin_constant_groups, catalog, supplementary_catalog};

const REFERENCE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/reference.md");

const EN_HINTS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../i18n/locales/en.ftl");

#[test]
fn the_reference_names_every_builtin() {
    let page = std::fs::read_to_string(REFERENCE_PATH)
        .expect("site/reference.md exists next to the crates");

    let mut missing = Vec::new();
    for entry in catalog() {
        if !page.contains(entry.name) {
            missing.push(entry.name);
        }
    }
    for name in supplementary_catalog() {
        if !page.contains(name.name) {
            missing.push(name.name);
        }
    }
    assert!(
        missing.is_empty(),
        "site/reference.md does not name these builtins: {missing:?}"
    );
}

#[test]
fn the_reference_names_every_builtin_constant() {
    let page = std::fs::read_to_string(REFERENCE_PATH)
        .expect("site/reference.md exists next to the crates");

    let mut missing = Vec::new();
    for (name, _) in builtin_constant_groups() {
        if !page.contains(name) {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "site/reference.md does not name these constants: {missing:?}"
    );
}

/// The TUI and web constants browsers render an empty hint when the
/// `key-hint-{name}` key is missing from English (the fallback key set):
/// a hint is an accessibility surface, so a missing English hint must
/// fail a test, not fall back silently. The other locales are pinned to
/// the English keys by i18n's keypad_hints_exist_in_every_locale.
#[test]
fn every_builtin_constant_has_an_english_hint() {
    let hints = std::fs::read_to_string(EN_HINTS_PATH)
        .expect("crates/i18n/locales/en.ftl sits next to the crates");

    let mut missing = Vec::new();
    for (name, _) in builtin_constant_groups() {
        let key = format!("key-hint-{name}");
        let defined = hints.lines().any(|line| match line.split_once(" = ") {
            Some((k, v)) => k == key && !v.trim().is_empty(),
            None => false,
        });
        if !defined {
            missing.push(key);
        }
    }
    assert!(
        missing.is_empty(),
        "en.ftl is missing non-empty hints for: {missing:?}"
    );
}

/// Catalog docs may not drift empty (ADR-0066): hover in editors reads
/// these strings, so every entry, curated or supplementary, carries a
/// signature and a one-line description, lifted from the reference.
#[test]
fn every_catalog_entry_carries_signature_and_description() {
    for entry in catalog().iter().chain(supplementary_catalog()) {
        assert!(
            !entry.signature.is_empty(),
            "{} has no signature",
            entry.name
        );
        assert!(
            !entry.description.is_empty(),
            "{} has no description",
            entry.name
        );
        assert!(
            !entry.description.contains('\u{2014}'),
            "{} description carries an em-dash (house style forbids them)",
            entry.name
        );
    }
}

/// The catalog docs are a lift of the reference's words (ADR-0066), so
/// they may not silently leave the page either: every piece of every
/// signature and description must still be on it. Pieces, because the
/// generator joins a name's overloads with " / " and sibling meanings
/// with "; ", and applies the house-style em-dash cleaning on the way
/// in. A reference edit that changes what hover says fails here until
/// the catalog is regenerated.
#[test]
fn catalog_docs_are_word_for_word_from_the_reference() {
    let page = std::fs::read_to_string(REFERENCE_PATH)
        .expect("site/reference.md exists next to the crates");
    let normalized = page.replace(" \u{2014} ", ": ").replace('\u{2014}', "-");

    let mut left = Vec::new();
    for entry in catalog().iter().chain(supplementary_catalog()) {
        for piece in entry.signature.split(" / ") {
            if !normalized.contains(piece) {
                left.push(format!("{}: signature {piece:?}", entry.name));
            }
        }
        for piece in entry.description.split("; ") {
            if !normalized.contains(piece) {
                left.push(format!("{}: description {piece:?}", entry.name));
            }
        }
    }
    assert!(
        left.is_empty(),
        "catalog docs no longer on the reference page: {left:?}"
    );
}

const ELLIPSIS: &str = "\u{2026}";

/// The backtick-delimited spans of a table cell: the function column
/// spells each signature in its own span (`deg(x)`, `rad(x)`), and a
/// span's parameter list may itself contain commas.
fn backtick_spans(cell: &str) -> Vec<&str> {
    let mut spans = Vec::new();
    let mut rest = cell;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        spans.push(&after[..close]);
        rest = &after[close + 1..];
    }
    spans
}

/// One signature the page documents: the name and the range of arities
/// the page promises the engine accepts. `[, opt]` spellings widen the
/// range; a named variadic tail (`x…`) pins the probe to the head,
/// which is all the page documents.
struct Signature {
    name: String,
    min: usize,
    max: usize,
}

enum SignatureShape {
    Concrete(Signature),
    /// `name(…)`: the cell spells the parameters on a sibling span and
    /// this one shares its shape, so the arity is inherited from the
    /// previous concrete signature in the same cell.
    InheritsArity,
    /// Not a readable signature at all: the page's function column
    /// changed shape and the guard needs updating.
    Unreadable,
}

fn parse_signature(span: &str) -> SignatureShape {
    let Some((name, rest)) = span.split_once('(') else {
        return SignatureShape::Unreadable;
    };
    let Some(params) = rest.strip_suffix(')') else {
        return SignatureShape::Unreadable;
    };
    if params.contains('(') {
        return SignatureShape::Unreadable;
    }
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return SignatureShape::Unreadable;
    }
    if params.trim().is_empty() {
        return SignatureShape::Concrete(Signature {
            name: name.to_string(),
            min: 0,
            max: 0,
        });
    }
    // A cell of nothing but ellipsis (`set(…)`) inherits its arity.
    let spelled = params.split(',').map(str::trim).filter(|p| !p.is_empty());
    if spelled.clone().all(|p| p == ELLIPSIS) {
        return SignatureShape::InheritsArity;
    }
    // `[, opt]` marks optional parameters. Required = parameters at
    // bracket depth 0; the full list rewrites the opening bracket into
    // the comma it stands for.
    let mut required = String::new();
    let mut all = String::new();
    let mut depth = 0usize;
    for ch in params.chars() {
        match ch {
            '[' => {
                depth += 1;
                all.push(',');
            }
            ']' => depth = depth.saturating_sub(1),
            c => {
                all.push(c);
                if depth == 0 {
                    required.push(c);
                }
            }
        }
    }
    let split = |s: &str| -> Vec<String> {
        s.split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty() && *p != ELLIPSIS)
            .map(String::from)
            .collect()
    };
    let required = split(&required);
    let all = split(&all);
    let variadic_tail = all.iter().any(|p| p.ends_with(ELLIPSIS));
    let min = required.len();
    let max = if variadic_tail { min } else { all.len() };
    if min == 0 || min > max {
        return SignatureShape::Unreadable;
    }
    SignatureShape::Concrete(Signature {
        name: name.to_string(),
        min,
        max,
    })
}

/// True arity complaints name their accepted counts: "expects 1
/// number", "expects 3 or 4 numbers", "takes 0 or 1 arguments",
/// "takes no arguments or two", "expects (jd, lat, lon)". Type
/// complaints ("expects a string, got 1 argument(s)", "expects two
/// same-length lists") name no count: the tail's number is what the
/// caller sent, which says nothing about acceptance. Returns the
/// accepted counts, or None when the message is not a count complaint.
fn accepted_counts(message: &str) -> Option<Vec<usize>> {
    for keyword in ["expects ", "takes "] {
        let mut from = 0;
        while let Some(at) = message[from..].find(keyword) {
            let rest = &message[from + at + keyword.len()..];
            if let Some(counts) = counts_after_keyword(rest) {
                return Some(counts);
            }
            from += at + keyword.len();
        }
    }
    None
}

fn counts_after_keyword(rest: &str) -> Option<Vec<usize>> {
    // The tuple spellings name their shape instead of a number.
    if let Some(params) = rest.strip_prefix('(') {
        let close = params.find(')')?;
        let inner = &params[..close];
        let is_names = !inner.trim().is_empty()
            && inner
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '_' || c == ',' || c == ' ');
        if !is_names {
            return None;
        }
        let n = inner.split(',').filter(|s| !s.trim().is_empty()).count();
        return Some(vec![n]);
    }
    if rest.starts_with("no arguments or two") {
        return Some(vec![0, 2]);
    }
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        // "a string", "a data list", "two same-length lists": types.
        return None;
    }
    let first: usize = digits.parse().ok()?;
    let tail = rest[digits.len()..].trim_start();
    if tail.starts_with(',') {
        // "bits expects 8, 16, 32, or 64": a parameter's values, not
        // the accepted count.
        return None;
    }
    if let Some(after_or) = tail.strip_prefix("or ") {
        let digits2: String = after_or
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits2.is_empty() {
            let second: usize = digits2.parse().ok()?;
            return Some(vec![first, second]);
        }
    }
    Some(vec![first])
}

/// Signatures, not just names: every `name(params)` span in section 10
/// is called through the engine with numeric placeholders, one per
/// documented parameter, probing both ends of a `[, opt]` range. An
/// unknown name means the builtin was renamed or removed; a count
/// complaint that excludes the documented arity means the page
/// describes the wrong shape, the way the six stale astronomy rows of
/// 2026-12-23 did (satx said two arguments where the engine wants
/// three, airmass showed an observer form, dist and diam said the
/// wrong unit). A type or domain error on the placeholder is the
/// success signal here: the builtin accepted the documented call
/// shape and rejected only the placeholder.
#[test]
fn every_reference_signature_is_callable_at_its_documented_arity() {
    let page = std::fs::read_to_string(REFERENCE_PATH)
        .expect("site/reference.md exists next to the crates");

    // The function column of every §10 row, with its line number.
    let section = page
        .split("## 10. Built-in functions")
        .nth(1)
        .expect("the reference has a section 10")
        .split("## 11.")
        .next()
        .expect("the reference has a section 11");
    let mut cells: Vec<(usize, &str)> = Vec::new();
    for (i, line) in section.lines().enumerate() {
        let Some(row) = line.strip_prefix('|') else {
            continue;
        };
        let Some((cell, _)) = row.split_once('|') else {
            continue;
        };
        let cell = cell.trim();
        if !cell.starts_with('`') {
            continue;
        }
        cells.push((i, cell));
    }
    assert!(
        cells.len() >= 80,
        "only {} §10 rows were readable; the page's table format may have changed",
        cells.len()
    );

    // Collect every documented (name, arity) the page promises.
    let mut documented: Vec<(String, usize)> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    for (row, cell) in cells {
        let mut inherited: Option<(usize, usize)> = None;
        for span in backtick_spans(cell) {
            match parse_signature(span) {
                SignatureShape::Concrete(sig) => {
                    for arity in sig.min..=sig.max {
                        documented.push((sig.name.clone(), arity));
                    }
                    inherited = Some((sig.min, sig.max));
                }
                SignatureShape::InheritsArity => match inherited {
                    Some((min, max)) => {
                        let name = span.split_once('(').unwrap().0.trim().to_string();
                        for arity in min..=max {
                            documented.push((name.clone(), arity));
                        }
                    }
                    None => unreadable.push(format!(
                        "row {row}: `{span}` inherits its arity but no concrete sibling precedes it in the cell; spell the parameters out"
                    )),
                },
                SignatureShape::Unreadable => {
                    unreadable.push(format!(
                        "row {row}: `{span}` in the function column is not a readable signature"
                    ));
                }
            }
        }
    }
    assert!(
        unreadable.is_empty(),
        "the reference's function column needs attention: {unreadable:?}"
    );

    let mut failures: Vec<String> = Vec::new();
    for (name, arity) in documented {
        let call = format!("{}({})", name, vec!["1"; arity].join(", "));
        match epher_core::evaluate(&call) {
            Ok(_) => {}
            Err(epher_core::EpherError::UnknownName(found)) => {
                failures.push(format!(
                    "{call}: unknown name `{found}`; the reference names a builtin the engine does not have"
                ));
            }
            Err(e) => {
                let message = e.to_string();
                if let Some(accepted) = accepted_counts(&message) {
                    if !accepted.contains(&arity) {
                        failures.push(format!(
                            "{call}: the engine says \"{message}\", which accepts {accepted:?} argument(s), but the reference documents {arity}"
                        ));
                    }
                }
                // Otherwise the placeholder was rejected by type or
                // domain: the shape exists, the placeholder is wrong.
            }
        }
    }
    assert!(
        failures.is_empty(),
        "reference signatures drift from the engine:\n{}",
        failures.join("\n")
    );
}
