//! Where one game's diagnostic lines go: the `deck: ` warnings, the refusals the engine answers
//! around, the panics it catches. The stdio server writes them to stderr, where the TS table keeps
//! them as the run's `engine-stderr.log`. An in-process [`crate::Engine`] runs many games in one
//! process, so each engine thread can send its own lines elsewhere (CON-52's pack check reads the
//! deck's warnings; CON-54's run folder keeps the rest).

use std::cell::RefCell;

/// Takes one message: usually one line, though an error message it quotes may hold a newline.
pub type Sink = Box<dyn FnMut(&str) + Send>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}

/// Writes `text` to this thread's sink, or to stderr when it has none. The sink is taken out of
/// the cell while it runs, so a line it logs itself goes to stderr; a sink that panics is dropped
/// and that line and the later ones go to stderr, so the engine thread lives on.
pub fn line(text: &str) {
    let Some(mut sink) = SINK.with(|s| s.borrow_mut().take()) else {
        eprintln!("{text}");
        return;
    };
    let wrote = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sink(text)));
    match wrote {
        Ok(()) => SINK.with(|s| *s.borrow_mut() = Some(sink)),
        Err(_) => eprintln!("{text}"),
    }
}

/// Sends this thread's lines to `sink` from now on.
pub(crate) fn set(sink: Sink) {
    SINK.with(|s| *s.borrow_mut() = Some(sink));
}

/// `eprintln!` for the engine's diagnostic lines: goes where this thread's lines go.
macro_rules! log_line {
    ($($arg:tt)*) => {
        $crate::log::line(&format!($($arg)*))
    };
}
pub(crate) use log_line;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    #[test]
    fn a_thread_with_a_sink_keeps_its_lines_and_others_keep_stderr() {
        let kept = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&kept);
        std::thread::spawn(move || {
            set(Box::new(move |text| {
                into.lock().unwrap().push(text.to_owned())
            }));
            log_line!("deck: {} has no fight card", "the mill road");
        })
        .join()
        .unwrap();
        // This thread has no sink: its line goes to stderr and not into the other thread's.
        log_line!("not kept");
        assert_eq!(
            *kept.lock().unwrap(),
            ["deck: the mill road has no fight card"]
        );
    }

    #[test]
    fn a_sink_that_logs_or_panics_leaves_the_thread_alive() {
        let kept = Arc::new(Mutex::new(Vec::new()));
        let into = Arc::clone(&kept);
        std::thread::spawn(move || {
            set(Box::new(move |text| {
                // Logged from inside the sink: goes to stderr, no double borrow.
                line("nested");
                assert!(text != "boom", "the sink broke");
                into.lock().unwrap().push(text.to_owned());
            }));
            log_line!("first");
            log_line!("boom");
            // The broken sink is gone: this one goes to stderr.
            log_line!("after");
        })
        .join()
        .unwrap();
        assert_eq!(*kept.lock().unwrap(), ["first"]);
    }
}
