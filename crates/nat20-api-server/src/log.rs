//! Where one game's diagnostic lines go: the `deck: ` warnings, the refusals the engine answers
//! around, the panics it catches. The stdio server writes them to stderr, where the TS table keeps
//! them as the run's `engine-stderr.log`. An in-process [`crate::Engine`] runs many games in one
//! process, so each engine thread can send its own lines elsewhere (CON-52's pack check reads the
//! deck's warnings; CON-54's run folder keeps the rest).

use std::cell::RefCell;

/// Takes one line, with no newline.
pub type Sink = Box<dyn FnMut(&str) + Send>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}

/// Writes `text` to this thread's sink, or to stderr when it has none.
pub fn line(text: &str) {
    SINK.with(|sink| match sink.borrow_mut().as_mut() {
        Some(sink) => sink(text),
        None => eprintln!("{text}"),
    });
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
}
