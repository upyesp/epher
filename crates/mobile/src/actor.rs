//! One thread that owns a value which cannot leave it (ADR-0100).
//!
//! Two core values are confined this way. `epher_core::Session` is
//! `!Send` (`Env` holds `Rc`), and `epher_i18n::Localizer` is neither
//! `Send` nor `Sync` (Fluent's bundle memoises formatting in a
//! `RefCell<TypeMap>`). UniFFI requires every exported object to be
//! `Send + Sync`, so neither can sit in a handle directly. Each gets a
//! worker: the value is built on the thread, inside [`Worker::spawn`], and
//! every request is a boxed closure run there.
//!
//! The closure's `Send` bound is the thread boundary. A request that
//! captured the confined value, or a reference to it, would fail to
//! compile, so nothing reference-counted crosses by construction. Only
//! owned, thread-safe values travel: the request's arguments in, the
//! reply out.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};

use crate::MobileError;

/// A request for the worker: it runs with exclusive access to the owned
/// value. `Box<dyn FnOnce(&mut T) + Send>` is a plain closure whose
/// captures must be thread-safe, while `T` itself never leaves its thread.
type Job<T> = Box<dyn FnOnce(&mut T) + Send + 'static>;

/// A handle to a value confined to its own thread. `Send + Sync` (a mutex
/// over a sender), whatever `T` is.
pub(crate) struct Worker<T> {
    jobs: Mutex<Sender<Job<T>>>,
}

impl<T: 'static> Worker<T> {
    /// Start the thread and build the owned value on it. `name` shows in
    /// crash reports, so the two workers stay distinguishable.
    pub(crate) fn spawn(
        name: &str,
        build: impl FnOnce() -> T + Send + 'static,
    ) -> Result<Self, MobileError> {
        let (jobs, queue) = mpsc::channel();
        std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || serve(queue, build()))
            .map_err(|_| MobileError::SessionUnavailable)?;
        Ok(Self {
            jobs: Mutex::new(jobs),
        })
    }

    /// Run `job` on the worker and wait for its answer.
    ///
    /// The reply channel is created per call, so answers cannot be matched
    /// to the wrong caller. The worker serialises the jobs: two threads
    /// calling at once still see one value's order, which is the behaviour
    /// the CLI and TUI get by owning their session.
    pub(crate) fn call<R, F>(&self, job: F) -> Result<R, MobileError>
    where
        R: Send + 'static,
        F: FnOnce(&mut T) -> R + Send + 'static,
    {
        let (reply, answer) = mpsc::channel();
        let queued = self.sender().send(Box::new(move |value| {
            // The caller is blocked on `answer`; a closed receiver would
            // mean it went away, in which case the answer is dropped.
            let _ = reply.send(job(value));
        }));
        queued.map_err(|_| MobileError::SessionUnavailable)?;
        answer.recv().map_err(|_| MobileError::SessionUnavailable)
    }

    fn sender(&self) -> MutexGuard<'_, Sender<Job<T>>> {
        // A poisoned lock means a panic while sending, which cannot leave
        // the channel in a bad state, so the inner sender is still sound.
        self.jobs
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

/// The worker loop. The value is created here, so it is never moved across
/// a thread boundary; the loop ends when every handle is dropped and the
/// channel closes.
fn serve<T>(queue: Receiver<Job<T>>, mut value: T) {
    while let Ok(job) = queue.recv() {
        job(&mut value);
    }
}
