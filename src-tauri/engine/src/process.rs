use process_wrap::std::{CommandWrap, KillOnDrop};
use std::io::{self, BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

/// Stops a download from another thread. Clones share the same state.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub(crate) enum Line {
    Out(String),
    Err(String),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Success,
    Failure,
    Cancelled,
}

/// Runs a program and hands over each line it writes. When cancelled, it also stops
/// every process the program started, and only returns once they are all gone.
pub(crate) fn run(
    mut command: Command,
    cancel: &CancelToken,
    mut on_line: impl FnMut(Line),
) -> io::Result<Outcome> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut command = CommandWrap::from(command);
    // If the app itself dies, the programs must not stay behind
    command.wrap(KillOnDrop);
    #[cfg(windows)]
    command
        .wrap(process_wrap::std::CreationFlags(
            crate::ytdlp::CREATE_NO_WINDOW,
        ))
        .wrap(process_wrap::std::JobObject);
    #[cfg(unix)]
    command.wrap(process_wrap::std::ProcessGroup::leader());

    let mut child = command.spawn()?;
    // One thread per output, so neither can fill up and block the program
    let (sender, lines) = mpsc::channel();
    if let Some(out) = child.stdout().take() {
        forward_lines(out, sender.clone(), Line::Out);
    }
    if let Some(err) = child.stderr().take() {
        forward_lines(err, sender, Line::Err);
    }

    let mut cancelled = false;
    loop {
        match lines.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => on_line(line),
            Err(RecvTimeoutError::Timeout) => {}
            // Every process has closed its output
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if !cancelled && cancel.is_cancelled() {
            cancelled = true;
            child.start_kill()?;
        }
    }
    let status = child.wait()?;

    Ok(if cancelled {
        Outcome::Cancelled
    } else if status.success() {
        Outcome::Success
    } else {
        Outcome::Failure
    })
}

fn forward_lines(
    output: impl Read + Send + 'static,
    sender: Sender<Line>,
    wrap: fn(String) -> Line,
) {
    thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line).trim_end().to_owned();
            if sender.send(wrap(line)).is_err() {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn shell(script: &str) -> Command {
        let (program, flag) = if cfg!(windows) {
            ("cmd", "/c")
        } else {
            ("sh", "-c")
        };
        let mut command = Command::new(program);
        command.args([flag, script]);
        command
    }

    #[test]
    fn reads_both_outputs() {
        let (mut out, mut err) = (vec![], vec![]);
        let outcome = run(
            shell("echo one&& echo two>&2"),
            &CancelToken::default(),
            |line| match line {
                Line::Out(text) => out.push(text),
                Line::Err(text) => err.push(text),
            },
        );
        assert_eq!(outcome.unwrap(), Outcome::Success);
        assert_eq!((out, err), (vec!["one".to_owned()], vec!["two".to_owned()]));
    }

    #[test]
    fn reports_failure() {
        let outcome = run(shell("exit 3"), &CancelToken::default(), |_| {});
        assert_eq!(outcome.unwrap(), Outcome::Failure);
    }

    /// The shell starts ping, which keeps the output open. If cancelling stopped only
    /// the shell, `run` would wait for ping to finish.
    #[test]
    fn cancelling_stops_the_whole_tree() {
        let script = if cfg!(windows) {
            "ping -n 30 127.0.0.1 & echo end"
        } else {
            "sleep 30; echo end"
        };
        let cancel = CancelToken::default();
        let start = Instant::now();
        let outcome = thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(500));
                cancel.cancel();
            });
            run(shell(script), &cancel, |_| {})
        });
        assert_eq!(outcome.unwrap(), Outcome::Cancelled);
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "took {:?}",
            start.elapsed()
        );
    }
}
