//! The facade's public seam: the functions and objects the generated Swift
//! and Kotlin call. Tests live here rather than beside the modules so they
//! exercise what an app can reach, not the actor's internals.

use std::sync::Arc;

use epher_mobile::{Graph, Localizer, Session, Store};

/// Every FFI handle must be `Send + Sync`: UniFFI lowers an object to a
/// reference-counted handle the foreign language may clone onto any
/// thread (uniffi 0.33 asserts the bound at macro expansion). The session
/// underneath is `!Send`, so this passing is itself the evidence that no
/// `Session`, `Env` or `Rc` lives in the handle.
fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn facade_handles_are_send_and_sync() {
    assert_send_sync::<Session>();
    assert_send_sync::<Localizer>();
    assert_send_sync::<Store>();
    assert_send_sync::<Graph>();
}

#[test]
fn an_evaluation_runs_through_the_facade() {
    let session = Session::new().expect("the worker thread starts");
    assert_eq!(session.submit("2 + 3 * 4".to_string()).unwrap(), "= 14");
    assert_eq!(session.history().unwrap().len(), 1);
    let row = &session.history().unwrap()[0];
    assert_eq!(row.expr, "2 + 3 * 4");
    assert_eq!(row.out.as_deref(), Some("= 14"));
}

#[test]
fn one_session_serves_calls_from_several_threads() {
    let session = Arc::new(Session::new().expect("the worker thread starts"));
    let mut workers = Vec::new();
    for n in 0..4 {
        let session = Arc::clone(&session);
        workers.push(std::thread::spawn(move || {
            session
                .submit(format!("{n} + 10"))
                .expect("the call reaches the worker")
        }));
    }
    for worker in workers {
        assert!(worker.join().expect("no panic").starts_with("= 1"));
    }
    assert_eq!(session.history().unwrap().len(), 4);
}
