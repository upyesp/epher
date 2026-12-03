//! The facade's binding generator (ADR-0100). It reads the metadata the
//! `uniffi` macros emit from the built library and writes the Swift and
//! Kotlin sources committed under `apps/ios` and `apps/android`;
//! `scripts/check-mobile-bindings` regenerates and diffs them.

fn main() {
    uniffi::uniffi_bindgen_main();
}
