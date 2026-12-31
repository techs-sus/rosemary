use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::{Arc, OnceLock};

use corefoundation::base::CFTypeRef;
use corefoundation::runloop::{self, Observer, activity};

thread_local! {
    static POOLS: RefCell<Vec<*mut c_void>> = const { RefCell::new(Vec::new()) };
    static TURN_DEPTH: Cell<usize> = const { Cell::new(0) };
}

struct Observers {
    push: Arc<Observer>,
    pop: Arc<Observer>,
}

fn observers() -> &'static Observers {
    static OBSERVERS: OnceLock<Observers> = OnceLock::new();
    OBSERVERS.get_or_init(|| Observers {
        push: runloop::new_observer(
            activity::ENTRY | activity::AFTER_WAITING,
            true,
            i32::MIN,
            Some(push),
            0,
        ),
        pop: runloop::new_observer(
            activity::BEFORE_WAITING | activity::EXIT,
            true,
            i32::MAX,
            Some(pop),
            0,
        ),
    })
}

unsafe extern "C" fn push(_observer: CFTypeRef, _activity: u32, _info: *mut c_void) {
    if TURN_DEPTH.with(|d| d.get() != 0) {
        return;
    }
    let token = objc::arc::pool_push();
    POOLS.with(|p| p.borrow_mut().push(token));
}

unsafe extern "C" fn pop(_observer: CFTypeRef, _activity: u32, _info: *mut c_void) {
    if TURN_DEPTH.with(|d| d.get() != 0) {
        return;
    }
    let token = POOLS.with(|p| p.borrow_mut().pop());
    if let Some(token) = token {
        objc::arc::pool_pop(token);
    }
}

/// Marks the AppKit turn pool as active on this thread while the guard lives.
pub(crate) struct TurnGuard;

impl TurnGuard {
    pub(crate) fn enter() -> Self {
        TURN_DEPTH.with(|d| d.set(d.get() + 1));
        Self
    }
}

impl Drop for TurnGuard {
    fn drop(&mut self) {
        TURN_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// Install the main-run-loop observers that bracket autorelease pools around
/// callback phases.
pub(crate) fn install() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let obs = observers();
        let loop_ = runloop::main();
        loop_.add_observer(&obs.push, runloop::COMMON_MODES);
        loop_.add_observer(&obs.pop, runloop::COMMON_MODES);
    });
}

/// Ensure the observers are present for a mode AppKit is about to service.
pub(crate) fn ensure_mode(mode: &str) {
    install();
    if mode == runloop::COMMON_MODES {
        return;
    }
    // Common-mode registration already covers common modes and modes added to
    // the common set later; a custom mode still needs an explicit registration.
    let obs = observers();
    let loop_ = runloop::main();
    loop_.add_observer(&obs.push, mode);
    loop_.add_observer(&obs.pop, mode);
}
