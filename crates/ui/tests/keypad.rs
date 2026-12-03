//! The keypad contract (ADR-0016, ADR-0100): the banks every frontend
//! paints, in the order it paints them, with the press's meaning.

use epher_ui::{
    keypad_banks, keypad_hint_key, Insert, KeyKind, KEYPAD_COLUMNS, KEYPAD_VISIBLE_ROWS,
};

#[test]
fn the_banks_are_the_ten_frontends_show_in_order() {
    let labels: Vec<&str> = keypad_banks().iter().map(|b| b.label).collect();
    assert_eq!(
        labels,
        ["123", "trig", "ƒ", "nΣ", "data", "dist", "$", "0x", "π∇", "☉"]
    );
    let names: Vec<&str> = keypad_banks().iter().map(|b| b.name).collect();
    assert_eq!(
        names,
        ["123", "trig", "fn", "num", "data", "dist", "fin", "0x", "var", "astro"]
    );
    let ids: Vec<&str> = keypad_banks().iter().map(|b| b.id).collect();
    assert_eq!(
        ids,
        ["digits", "trig", "func", "num", "data", "dist", "fin", "conv", "const", "astro"]
    );
}

#[test]
fn the_digits_bank_stays_frozen_at_five_rows_of_five() {
    // ADR-0042 amendment: the digits bank is frozen across all
    // frontends; changing it needs the project owner's approval.
    let digits = keypad_banks()[0];
    assert_eq!(digits.keys.len(), 5);
    let flats: Vec<&str> = digits
        .keys
        .iter()
        .flat_map(|r| r.iter())
        .map(|k| k.label)
        .collect();
    assert_eq!(
        flats,
        [
            "C", "⌫", "(", ")", "÷", "7", "8", "9", "×", "−", "4", "5", "6", "+", "^", "1", "2",
            "3", ";", ",", "0", ".", "\u{23CE}", "="
        ]
    );
    // 24 keys fill 25 cells: "=" spans the last two (ADR-0042).
    let cells: u32 = digits
        .keys
        .iter()
        .flat_map(|r| r.iter())
        .map(|k| u32::from(k.span))
        .sum();
    assert_eq!(cells, (KEYPAD_COLUMNS * 5) as u32);
}

#[test]
fn every_bank_but_astronomy_fits_the_visible_grid() {
    // ADR-0039: five columns by five visible rows, and a spanning key
    // counts as two cells. A bank wider than that scrolls inside the same
    // rows; the astronomy bank is the one allowed to, so every other bank
    // must fit like 123 does.
    let cells = KEYPAD_COLUMNS * KEYPAD_VISIBLE_ROWS;
    for bank in keypad_banks() {
        if bank.id == "astro" {
            continue; // ADR-0039: the astronomy bank scrolls by design
        }
        let spans: usize = bank
            .keys
            .iter()
            .flat_map(|r| r.iter())
            .map(|k| usize::from(k.span))
            .sum();
        assert!(
            spans <= cells,
            "bank {} needs {spans} cells, the grid holds {cells}",
            bank.id
        );
    }
}

#[test]
fn a_press_carries_the_same_meaning_on_every_frontend() {
    let all: Vec<&epher_ui::KeypadKey> = keypad_banks()
        .iter()
        .flat_map(|b| b.keys.iter())
        .flat_map(|r| r.iter())
        .collect();
    let key = |label: &str| *all.iter().find(|k| k.label == label).unwrap();
    // Functions insert the call's opening paren, the caret stays inside.
    assert_eq!(key("sin").insert, Insert::Call("sin"));
    // Constants and commands insert their token; a command carries its
    // separating space (ADR-0016).
    assert_eq!(key("pi").insert, Insert::Text("pi"));
    assert_eq!(key("graph").insert, Insert::Text("graph "));
    // The digits bank's three actions (ADR-0016 amendment).
    assert_eq!(key("C").insert, Insert::Clear);
    assert_eq!(key("⌫").insert, Insert::Backspace);
    assert_eq!(key("=").insert, Insert::Submit);
    // The newline key composes multi-line scripts on touch.
    assert_eq!(key("\u{23CE}").insert, Insert::Text("\n"));
}

#[test]
fn every_non_digit_key_names_an_ftl_hint() {
    for bank in keypad_banks() {
        for row in bank.keys {
            for k in *row {
                let self_evident = k.label.chars().all(|c| c.is_ascii_digit()) || k.label == ".";
                if self_evident {
                    assert_eq!(k.hint, None, "{} needs no hint", k.label);
                } else {
                    let hint = k
                        .hint
                        .unwrap_or_else(|| panic!("{} is missing a hint", k.label));
                    assert!(hint.starts_with("key-hint-"), "{}: {hint}", k.label);
                    assert_eq!(
                        keypad_hint_key(k.label),
                        Some(hint),
                        "{} is not found by label",
                        k.label
                    );
                }
            }
        }
    }
}

#[test]
fn a_unit_suffix_is_distinguishable_from_its_constant() {
    // ADR-0016 amendment: the astro bank's unit-suffix keys insert with
    // a leading space and wear a marker, so `pc` and `pc·` read apart.
    let astro = keypad_banks()[9];
    let flat: Vec<&epher_ui::KeypadKey> = astro.keys.iter().flat_map(|r| r.iter()).collect();
    let constant = flat.iter().find(|k| k.label == "pc").unwrap();
    let suffix = flat.iter().find(|k| k.label == "pc·").unwrap();
    assert_eq!(constant.insert, Insert::Text("pc"));
    assert_eq!(suffix.insert, Insert::Text(" pc"));
    assert_eq!(suffix.hint, Some("key-hint-u-pc"));
    assert_eq!(suffix.plain_label(), "pc");
    assert_eq!(constant.plain_label(), "pc");
}

#[test]
fn the_kind_keeps_the_web_styling_classes_distinct() {
    let all: Vec<&epher_ui::KeypadKey> = keypad_banks()
        .iter()
        .flat_map(|b| b.keys.iter())
        .flat_map(|r| r.iter())
        .collect();
    let kind = |label: &str| all.iter().find(|k| k.label == label).unwrap().kind;
    assert_eq!(kind("7"), KeyKind::Digit);
    assert_eq!(kind("+"), KeyKind::Operator);
    assert_eq!(kind("sin"), KeyKind::Function);
    assert_eq!(kind("C"), KeyKind::Action);
    assert_eq!(kind("="), KeyKind::Equals);
    // A constant is painted like a function, though it inserts bare text.
    assert_eq!(kind("pi"), KeyKind::Function);
}
