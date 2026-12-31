//! Child processes: every CLI call goes through here.
//!
//! Each child runs in its own process group (Unix) so that a timeout or a cancelled read
//! takes its helpers down with it, and without a console window (Windows). Nothing is
//! inherited on stdin; stderr is discarded unless asked for.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

/// Longest line read from a child; a longer one is an error, not an allocation.
const MAX_LINE: u64 = 4 * 1024 * 1024;
/// Most output kept from a run-to-completion child.
const MAX_OUTPUT: u64 = 1024 * 1024;

#[derive(Debug)]
pub enum ProcessError {
    Spawn(io::Error),
    Io(io::Error),
    Timeout,
    /// The child closed its output before answering.
    Exited,
    LineTooLong,
}

impl fmt::Display for ProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(e) => write!(f, "could not start: {e}"),
            Self::Io(e) => write!(f, "i/o error: {e}"),
            Self::Timeout => f.write_str("timed out"),
            Self::Exited => f.write_str("exited without answering"),
            Self::LineTooLong => f.write_str("answer too large"),
        }
    }
}

impl std::error::Error for ProcessError {}

/// What to start: program, arguments, environment changes and working folder.
#[derive(Debug, Clone)]
pub struct Spec {
    program: PathBuf,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    env_remove: Vec<OsString>,
    cwd: PathBuf,
}

impl Spec {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            env_remove: Vec::new(),
            // Never a project folder: CLIs read config from their working folder.
            cwd: std::env::temp_dir(),
        }
    }

    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn env_remove(mut self, key: impl Into<OsString>) -> Self {
        self.env_remove.push(key.into());
        self
    }

    /// The command, ready to spawn. `path_env` becomes the child's PATH so that CLIs
    /// installed through npm find `node`.
    pub(crate) fn command(&self, path_env: &OsStr) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .current_dir(&self.cwd)
            .env("PATH", path_env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        for key in &self.env_remove {
            command.env_remove(key);
        }
        for (key, value) in &self.env {
            command.env(key, value);
        }
        #[cfg(unix)]
        command.process_group(0);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        command
    }
}

/// Stops a child and, on Unix, everything it started.
pub(crate) fn terminate(child: &mut Child) {
    #[cfg(unix)]
    if let Some(pid) = child.id().and_then(|pid| i32::try_from(pid).ok()) {
        // The child leads its own group (process_group(0)): signal the whole group.
        #[allow(unsafe_code)]
        // SAFETY: kill(2) with a negative pid only sends a signal; no memory is touched.
        unsafe {
            libc::kill(-pid, libc::SIGTERM);
        }
    }
    let _ = child.start_kill();
}

/// Result of a child that ran to completion.
#[derive(Debug)]
pub struct Output {
    /// Exit code; `None` when killed by a signal.
    pub code: Option<i32>,
    pub stdout: Vec<u8>,
}

impl Output {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }
}

/// Runs a child to completion within `limit`, keeping at most 1 MiB of its output.
pub async fn run(spec: &Spec, path_env: &OsStr, limit: Duration) -> Result<Output, ProcessError> {
    let mut child = spec
        .command(path_env)
        .spawn()
        .map_err(ProcessError::Spawn)?;
    let mut stdout = child.stdout.take().ok_or(ProcessError::Exited)?;
    let work = async {
        let mut buffer = Vec::new();
        // One byte past the limit tells "too much" from "exactly the limit". Past it, stop:
        // waiting would leave a child that keeps writing blocked on a full pipe until the
        // timeout, and the answer is unusable anyway.
        (&mut stdout)
            .take(MAX_OUTPUT + 1)
            .read_to_end(&mut buffer)
            .await
            .map_err(ProcessError::Io)?;
        if buffer.len() as u64 > MAX_OUTPUT {
            return Err(ProcessError::LineTooLong);
        }
        let status = child.wait().await.map_err(ProcessError::Io)?;
        Ok::<_, ProcessError>(Output {
            code: status.code(),
            stdout: buffer,
        })
    };
    match tokio::time::timeout(limit, work).await {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(error)) => {
            terminate(&mut child);
            Err(error)
        }
        Err(_) => {
            terminate(&mut child);
            Err(ProcessError::Timeout)
        }
    }
}

/// A child spoken to in JSON lines over stdin / stdout (Codex app-server, Claude's
/// stream-json mode). Dropping it stops the child.
pub struct JsonLines {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl JsonLines {
    pub fn spawn(spec: &Spec, path_env: &OsStr) -> Result<Self, ProcessError> {
        let mut command = spec.command(path_env);
        command.stdin(Stdio::piped());
        let mut child = command.spawn().map_err(ProcessError::Spawn)?;
        let stdin = child.stdin.take().ok_or(ProcessError::Exited)?;
        let stdout = child.stdout.take().ok_or(ProcessError::Exited)?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    pub async fn send(&mut self, value: &Value) -> Result<(), ProcessError> {
        let mut line = serde_json::to_vec(value).map_err(|e| ProcessError::Io(e.into()))?;
        line.push(b'\n');
        self.stdin
            .write_all(&line)
            .await
            .map_err(ProcessError::Io)?;
        self.stdin.flush().await.map_err(ProcessError::Io)
    }

    /// The next JSON value; lines that are not JSON are skipped. `None` at end of output.
    pub async fn next(&mut self) -> Result<Option<Value>, ProcessError> {
        let mut line = Vec::new();
        loop {
            line.clear();
            let read = (&mut self.stdout)
                .take(MAX_LINE)
                .read_until(b'\n', &mut line)
                .await
                .map_err(ProcessError::Io)?;
            if read == 0 {
                return Ok(None);
            }
            if read as u64 >= MAX_LINE && line.last() != Some(&b'\n') {
                return Err(ProcessError::LineTooLong);
            }
            if let Ok(value) = serde_json::from_slice::<Value>(&line) {
                return Ok(Some(value));
            }
        }
    }

    /// Reads until a value `pick` accepts. The caller bounds the wait with a timeout.
    pub async fn until(
        &mut self,
        mut pick: impl FnMut(&Value) -> bool,
    ) -> Result<Value, ProcessError> {
        while let Some(value) = self.next().await? {
            if pick(&value) {
                return Ok(value);
            }
        }
        Err(ProcessError::Exited)
    }
}

impl Drop for JsonLines {
    fn drop(&mut self) {
        terminate(&mut self.child);
    }
}

/// Bounds a whole conversation with a child; the child is stopped when time runs out
/// (its handle is dropped with the future).
pub async fn within<T>(
    limit: Duration,
    work: impl Future<Output = Result<T, ProcessError>>,
) -> Result<T, ProcessError> {
    tokio::time::timeout(limit, work)
        .await
        .unwrap_or(Err(ProcessError::Timeout))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serde_json::json;

    fn path() -> OsString {
        std::env::var_os("PATH").unwrap_or_default()
    }

    #[tokio::test]
    async fn runs_and_captures_output() {
        let spec = Spec::new("/bin/sh").args(["-c", "printf hello; exit 3"]);
        let output = run(&spec, &path(), Duration::from_secs(5)).await.unwrap();
        assert_eq!(output.stdout, b"hello");
        assert_eq!(output.code, Some(3));
    }

    #[tokio::test]
    async fn times_out_and_kills() {
        let spec = Spec::new("/bin/sh").args(["-c", "sleep 30"]);
        let started = std::time::Instant::now();
        let result = run(&spec, &path(), Duration::from_millis(200)).await;
        assert!(matches!(result, Err(ProcessError::Timeout)));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn talks_json_lines_and_skips_noise() {
        // Echoes every stdin line back, after a line of noise.
        let spec = Spec::new("/bin/sh")
            .args(["-c", "echo not-json; while read -r l; do echo \"$l\"; done"]);
        let mut session = JsonLines::spawn(&spec, &path()).unwrap();
        session.send(&json!({"id": 1})).await.unwrap();
        session.send(&json!({"id": 2})).await.unwrap();
        let answer = within(Duration::from_secs(5), session.until(|v| v["id"] == 2))
            .await
            .unwrap();
        assert_eq!(answer, json!({"id": 2}));
    }

    #[tokio::test]
    async fn reports_child_that_exits_early() {
        let spec = Spec::new("/bin/sh").args(["-c", "echo '{\"x\":1}'"]);
        let mut session = JsonLines::spawn(&spec, &path()).unwrap();
        let result = within(Duration::from_secs(5), session.until(|v| v["id"] == 1)).await;
        assert!(matches!(result, Err(ProcessError::Exited)));
    }

    #[tokio::test]
    async fn missing_program_is_a_spawn_error() {
        let spec = Spec::new("/nonexistent/agent-limits-test");
        assert!(matches!(
            run(&spec, &path(), Duration::from_secs(1)).await,
            Err(ProcessError::Spawn(_))
        ));
    }
}
