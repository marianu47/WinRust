//! topbar: starting worker threads, and who may write the look files in %ProgramData%\WinRust.

/// A worker nobody waits for. False when Windows refuses the thread (memory runs short): `thread::spawn` panics then,
/// and a panic ends the bar.
pub(crate) fn spawn(f: impl FnOnce() + Send + 'static) -> bool {
    std::thread::Builder::new().spawn(f).is_ok()
}

/// The same for work that must not overlap: nothing starts while `busy` is set, and it is cleared when `f` ends.
pub(crate) fn spawn_one(busy: &'static std::sync::atomic::AtomicBool, f: impl FnOnce() + Send + 'static) {
    if busy.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let started = spawn(move || {
        f();
        busy.store(false, std::sync::atomic::Ordering::Relaxed);
    });
    if !started {
        busy.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

#[test]
fn work_that_must_not_overlap_runs_again_after_it_ended() {
    use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::channel};
    static BUSY: AtomicBool = AtomicBool::new(false);
    let (go, wait) = channel::<()>();
    spawn_one(&BUSY, move || _ = wait.recv());
    spawn_one(&BUSY, || panic!("overlapped"));
    go.send(()).unwrap();
    while BUSY.load(Relaxed) { std::thread::yield_now(); }
    let (done, ran) = channel();
    spawn_one(&BUSY, move || done.send(()).unwrap());
    ran.recv().unwrap();
}

/// Each account of this PC may change the look the bar saved. Files of an administrator (an upstream bar) keep their rights.
pub(crate) fn let_users_write() {
    spawn(|| winrust_common::style::let_users_write(winrust_common::style::SHARED_FILES));
}
