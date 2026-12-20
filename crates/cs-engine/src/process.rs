//! Sidecar process execution with streamed lines and cooperative cancellation.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::types::StreamKind;

/// Cross-thread cancellation token for a running engine process.
#[derive(Debug, Clone, Default)]
pub struct CancelFlag {
    flag: Arc<AtomicBool>,
}

impl CancelFlag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation. Killing the process tree happens asynchronously
    /// in the process watcher (within ~25 ms).
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// Result of running a sidecar command.
#[derive(Debug, Clone)]
pub struct ProcessOutput {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub cancelled: bool,
    pub duration_ms: u64,
}

/// Run `program` with `args` in `cwd`, streaming lines to `on_line`.
///
/// The child is placed in its own process group on Unix so cancellation kills
/// Chrome/Calibre descendants too (Windows uses `taskkill /T /F`). The UI
/// thread must never call this directly; use `background_spawn`/a worker.
pub fn run_process(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    cancel: &CancelFlag,
    on_line: &mut dyn FnMut(StreamKind, String),
) -> std::io::Result<ProcessOutput> {
    let started = Instant::now();
    if cancel.is_cancelled() {
        return Ok(ProcessOutput {
            success: false,
            code: None,
            stdout: String::new(),
            stderr: String::new(),
            cancelled: true,
            duration_ms: 0,
        });
    }

    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command.spawn()?;
    let pid = child.id();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (tx, rx) = std::sync::mpsc::channel::<(StreamKind, String)>();
    let stdout_handle = stdout.map(|pipe| {
        let tx = tx.clone();
        std::thread::spawn(move || read_pipe(pipe, StreamKind::Stdout, &tx))
    });
    let stderr_handle = stderr.map(|pipe| {
        let tx = tx.clone();
        std::thread::spawn(move || read_pipe(pipe, StreamKind::Stderr, &tx))
    });
    drop(tx);

    let done = Arc::new(AtomicBool::new(false));
    let watcher_done = Arc::clone(&done);
    let watcher_cancel = cancel.clone();
    let watcher = std::thread::spawn(move || {
        while !watcher_done.load(Ordering::Relaxed) {
            if watcher_cancel.is_cancelled() {
                kill_tree(pid);
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    });

    let mut stdout_buf = String::new();
    let mut stderr_buf = String::new();
    while let Ok((kind, line)) = rx.recv() {
        match kind {
            StreamKind::Stdout => {
                stdout_buf.push_str(&line);
                stdout_buf.push('\n');
            },
            StreamKind::Stderr => {
                stderr_buf.push_str(&line);
                stderr_buf.push('\n');
            },
        }
        on_line(kind, line);
    }

    let status = child.wait();
    done.store(true, Ordering::Relaxed);
    let _ = watcher.join();
    if let Some(handle) = stdout_handle {
        let _ = handle.join();
    }
    if let Some(handle) = stderr_handle {
        let _ = handle.join();
    }

    let status = status?;
    Ok(ProcessOutput {
        success: status.success(),
        code: status.code(),
        stdout: stdout_buf,
        stderr: stderr_buf,
        cancelled: cancel.is_cancelled(),
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    })
}

fn read_pipe<R: Read>(
    pipe: R,
    kind: StreamKind,
    tx: &std::sync::mpsc::Sender<(StreamKind, String)>,
) {
    let mut reader = BufReader::new(pipe);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_) => {
                while matches!(buf.last(), Some(b'\n' | b'\r')) {
                    buf.pop();
                }
                let line = String::from_utf8_lossy(&buf).into_owned();
                if tx.send((kind, line)).is_err() {
                    break;
                }
            },
            Err(_) => break,
        }
    }
}

#[cfg(unix)]
fn kill_tree(pid: u32) {
    // `kill -KILL -- -PID` signals the whole process group without `unsafe`.
    let group = format!("-{pid}");
    let _ = Command::new("kill")
        .args(["-KILL", "--", &group])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(windows)]
fn kill_tree(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
