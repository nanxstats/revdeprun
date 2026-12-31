use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;

use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};

/// Reports task progress on stderr with terminal spinners.
#[derive(Clone)]
pub struct Progress {
    multi: Arc<MultiProgress>,
    spinner_style: ProgressStyle,
}

impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

impl Progress {
    /// Creates a progress reporter that writes to stderr.
    pub fn new() -> Self {
        let multi = MultiProgress::with_draw_target(ProgressDrawTarget::stderr());
        let spinner_style = ProgressStyle::with_template("{spinner:.green} {msg}")
            .unwrap_or_else(|_| ProgressStyle::default_spinner())
            .tick_strings(&["-", "\\", "|", "/"]);

        Self {
            multi: Arc::new(multi),
            spinner_style,
        }
    }

    /// Starts a spinner task with `label`.
    pub fn task(&self, label: impl Into<String>) -> Task {
        let label = label.into();
        let bar = self.multi.add(ProgressBar::new_spinner());
        bar.set_style(self.spinner_style.clone());
        bar.set_message(label.clone());
        bar.enable_steady_tick(Duration::from_millis(80));

        Task {
            bar,
            label,
            finished: false,
        }
    }

    /// Prints a line to stderr, even when stderr is not a terminal.
    pub fn println(&self, message: impl AsRef<str>) {
        self.println_with_fallback(message.as_ref(), io::stderr());
    }

    fn println_with_fallback(&self, message: &str, mut fallback: impl Write) {
        if self.multi.is_hidden() {
            // Hidden progress targets discard messages as well as progress bars.
            let _ = writeln!(fallback, "{message}");
        } else {
            let _ = self.multi.println(message);
        }
    }

    /// Runs `operation` while spinner rendering is paused.
    pub fn suspend<F, T>(&self, operation: F) -> T
    where
        F: FnOnce() -> T,
    {
        self.multi.suspend(operation)
    }
}

/// Active spinner task returned by [`Progress::task`].
pub struct Task {
    bar: ProgressBar,
    label: String,
    finished: bool,
}

impl Task {
    /// Finishes the task and displays `message`.
    pub fn finish_with_message(mut self, message: impl Into<String>) {
        self.finished = true;
        self.bar.finish_with_message(message.into());
    }

    /// Abandons the task and displays `message`.
    pub fn fail(mut self, message: impl Into<String>) {
        self.finished = true;
        self.bar.abandon_with_message(message.into());
    }

    /// Returns a clone of the underlying progress bar for external updates.
    pub fn progress_bar(&self) -> ProgressBar {
        self.bar.clone()
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        if !self.finished {
            self.bar
                .abandon_with_message(format!("{} (canceled)", self.label));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_standalone_messages_when_progress_is_hidden() {
        let progress = Progress::new();
        progress.multi.set_draw_target(ProgressDrawTarget::hidden());
        let mut output = Vec::new();

        progress.println_with_fallback("Bundle ready.\n  tar -xf results.tar.zst", &mut output);

        assert_eq!(output, b"Bundle ready.\n  tar -xf results.tar.zst\n");
    }
}
