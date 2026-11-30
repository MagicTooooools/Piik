//! A Quick Tunnel is one owned cloudflared child; cloudflared owns reconnection.
//! A site's public address is a [`Link`]: the site outlives the child that carries it.
use anyhow::{bail, Context, Result};
use std::{
    future::Future,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, BufReader},
    process::{Child, Command},
    sync::oneshot,
    task::JoinHandle,
    time::timeout,
};
use url::Url;
use uuid::Uuid;

const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_LOG_LINE: usize = 64 * 1024;

#[derive(Debug)]
pub struct Failure {
    pub reason: &'static str,
    detail: String,
}
impl Failure {
    fn new(reason: &'static str, detail: impl std::fmt::Display) -> Self {
        Self {
            reason,
            detail: detail.to_string(),
        }
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.detail)
    }
}
impl std::error::Error for Failure {}

pub struct Tunnel {
    origin: String,
    // Dropping an unfinished start or a live owner also wakes the child owner.
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<Result<()>>>,
}

impl Tunnel {
    pub fn origin(&self) -> &str {
        &self.origin
    }

    pub async fn wait(&mut self) -> Result<()> {
        let Some(task) = self.task.as_mut() else {
            return Ok(());
        };
        let result = task.await;
        self.task = None;
        result.context("public tunnel task failed")?
    }

    pub async fn close(mut self) -> Result<()> {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        self.wait().await
    }
}

/// What a site started with a public link has for an address at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Address {
    Acquiring,
    Published(String),
    /// None, and none on its way: why the last carrier ended or could not start.
    Unavailable(&'static str),
}
impl Address {
    pub fn origin(&self) -> Option<&str> {
        match self {
            Self::Published(origin) => Some(origin),
            _ => None,
        }
    }
}

enum Carrier {
    Acquiring {
        // Dropping it cancels the acquisition, which closes its child.
        _cancel: oneshot::Sender<()>,
        task: JoinHandle<std::result::Result<Tunnel, Failure>>,
    },
    Published(Tunnel),
    Unavailable(&'static str),
}

/// The temporary public address of one local site. A carrier that ends is replaced once without
/// being asked. A second loss leaves the site without an address until its person asks for one,
/// so an address that keeps failing is not rotated without end.
pub struct Link {
    executable: PathBuf,
    local_origin: String,
    carrier: Carrier,
    spare: bool,
}

impl Link {
    /// The first carrier is the caller's: a site asked for with a link does not start without one.
    pub fn published(executable: PathBuf, local_origin: String, tunnel: Tunnel) -> Self {
        Self {
            executable,
            local_origin,
            carrier: Carrier::Published(tunnel),
            spare: true,
        }
    }

    pub fn address(&self) -> Address {
        match &self.carrier {
            Carrier::Acquiring { .. } => Address::Acquiring,
            Carrier::Published(tunnel) => Address::Published(tunnel.origin().to_owned()),
            Carrier::Unavailable(reason) => Address::Unavailable(reason),
        }
    }

    /// Resolves with the new address when it changes: the carrier ended, or an acquisition
    /// finished either way. Never resolves while there is no carrier and none is being acquired.
    pub async fn changed(&mut self) -> Address {
        let next = match &mut self.carrier {
            Carrier::Unavailable(_) => std::future::pending().await,
            Carrier::Published(tunnel) => {
                // The child's status and nothing it wrote.
                let ended = match tunnel.wait().await {
                    Ok(()) => "closed".to_owned(),
                    Err(error) => error.to_string(),
                };
                log::warn!(target: "piik.app", "public tunnel ended: {ended}");
                None
            }
            Carrier::Acquiring { task, .. } => Some(match task.await {
                Ok(Ok(tunnel)) => Carrier::Published(tunnel),
                Ok(Err(failure)) => {
                    log::warn!(target: "piik.app", "public tunnel not acquired: {}", failure.reason);
                    Carrier::Unavailable(failure.reason)
                }
                Err(_) => Carrier::Unavailable("tunnel-start"),
            }),
        };
        match next {
            Some(carrier) => self.carrier = carrier,
            None if std::mem::take(&mut self.spare) => self.acquire(),
            None => self.carrier = Carrier::Unavailable("tunnel-exited"),
        }
        self.address()
    }

    /// The person asks for another address. An acquisition already under way is the answer.
    pub async fn replace(&mut self) -> Address {
        if !matches!(self.carrier, Carrier::Acquiring { .. }) {
            self.retire().await;
            self.spare = true;
            self.acquire();
        }
        self.address()
    }

    pub async fn close(mut self) {
        self.retire().await;
    }

    fn acquire(&mut self) {
        let (cancel, cancelled) = oneshot::channel::<()>();
        let (executable, local_origin) = (self.executable.clone(), self.local_origin.clone());
        let task = tokio::spawn(async move {
            start(&executable, &local_origin, async {
                let _ = cancelled.await;
            })
            .await
        });
        self.carrier = Carrier::Acquiring { _cancel: cancel, task };
    }

    async fn retire(&mut self) {
        let tunnel = match std::mem::replace(&mut self.carrier, Carrier::Unavailable("tunnel-stopped")) {
            Carrier::Published(tunnel) => Some(tunnel),
            Carrier::Acquiring { _cancel, task } => {
                drop(_cancel);
                task.await.ok().and_then(std::result::Result::ok)
            }
            Carrier::Unavailable(_) => None,
        };
        if let Some(tunnel) = tunnel {
            if let Err(error) = tunnel.close().await {
                eprintln!("App tunnel cleanup: {error}");
            }
        }
    }
}

/// Cancellation covers acquisition. A returned tunnel is explicitly closed after
/// the caller has drained its local service, preserving ordered App shutdown.
pub async fn start(
    executable: &Path,
    local_origin: &str,
    cancelled: impl Future<Output = ()>,
) -> std::result::Result<Tunnel, Failure> {
    let origin = Url::parse(local_origin).map_err(|error| Failure::new("tunnel-start", error))?;
    let loopback = match origin.host() {
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    };
    if origin.scheme() != "http"
        || !loopback
        || origin.port_or_known_default() == Some(0)
        || !origin.username().is_empty()
        || origin.password().is_some()
        || origin.path() != "/"
        || origin.query().is_some()
        || origin.fragment().is_some()
    {
        return Err(Failure::new(
            "tunnel-start",
            "invalid tunnel loopback origin",
        ));
    }

    let config = TemporaryConfig::new().map_err(|error| Failure::new("tunnel-start", error))?;
    let mut command = Command::new(executable);
    command
        .args(["tunnel", "--config"])
        .arg(&config.0)
        .args([
            "--no-autoupdate",
            "--loglevel",
            "info",
            "--output",
            "json",
            "--protocol",
            "auto",
            "--max-edge-addr-retries",
            "0",
            "--url",
            local_origin,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // An inherited named-tunnel selection must not replace this Quick Tunnel.
    for (key, _) in std::env::vars_os() {
        if key
            .to_str()
            .is_some_and(|key| key.to_ascii_uppercase().starts_with("TUNNEL_"))
        {
            command.env_remove(key);
        }
    }
    #[cfg(windows)]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    #[cfg(windows)]
    let job = piik_channel_native::windows_job::Job::new()
        .map_err(|error| Failure::new("tunnel-start", error))?;
    let mut child = command.spawn().map_err(|error| {
        Failure::new(
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
            ) {
                "tunnel-unavailable"
            } else {
                "tunnel-start"
            },
            error,
        )
    })?;
    let setup = (|| -> Result<_> {
        #[cfg(windows)]
        job.assign(
            child
                .raw_handle()
                .context("missing tunnel process handle")?,
        )?;
        let stdout = piik_channel_native::child_output::stdout(&mut child)?;
        let stderr = piik_channel_native::child_output::stderr(&mut child)?;
        Ok((stdout, stderr))
    })();
    let (stdout, stderr) = match setup {
        Ok(streams) => streams,
        Err(error) => {
            child
                .kill()
                .await
                .map_err(|error| Failure::new("tunnel-start", error))?;
            return Err(Failure::new("tunnel-start", error));
        }
    };
    let (ready, registered) = oneshot::channel();
    let (stop, stopped) = oneshot::channel();
    let task = tokio::spawn(async move {
        #[cfg(windows)]
        let _job = job;
        let _config = config;
        let result = supervise(&mut child, stdout, stderr, ready, stopped).await;
        // Every exit (including malformed output and a dropped startup future)
        // joins the child before releasing its temporary configuration.
        if child.try_wait()?.is_none() {
            child.kill().await.context("public tunnel could not stop")?;
        }
        result
    });
    let mut tunnel = Tunnel {
        origin: String::new(),
        stop: Some(stop),
        task: Some(task),
    };
    let acquired = tokio::select! {
        biased;
        _ = cancelled => Err(Failure::new("tunnel-stopped", "public tunnel startup cancelled")),
        result = timeout(STARTUP_TIMEOUT, registered) => match result {
            Ok(Ok(origin)) => Ok(origin),
            Ok(Err(_)) => Err(Failure::new("tunnel-exited", "public tunnel exited before connecting")),
            Err(_) => Err(Failure::new("tunnel-timeout", "public tunnel did not connect within 30 seconds")),
        }
    };
    match acquired {
        Ok(origin) => {
            tunnel.origin = origin;
            Ok(tunnel)
        }
        Err(mut error) => {
            if let Err(cause) = tunnel.close().await {
                error.detail = format!("{}: {cause}", error.detail);
            }
            Err(error)
        }
    }
}

async fn supervise(
    child: &mut Child,
    stdout: impl AsyncRead + Unpin,
    stderr: impl AsyncRead + Unpin,
    ready: oneshot::Sender<String>,
    mut stopped: oneshot::Receiver<()>,
) -> Result<()> {
    let (mut stdout, mut stderr) = (BufReader::new(stdout), BufReader::new(stderr));
    // The other pipe winning select must not discard a partly read line.
    let (mut stdout_line, mut stderr_line) = (Vec::new(), Vec::new());
    let (mut stdout_closed, mut stderr_closed) = (false, false);
    let mut ready = Some(ready);
    let mut origin = None;
    let mut registered = false;
    loop {
        let line = tokio::select! {
            _ = &mut stopped => return Ok(()),
            status = child.wait() => bail!("public tunnel exited: {}", status?),
            line = log_line(&mut stdout, &mut stdout_line), if !stdout_closed => {
                let line = line?;
                stdout_closed = line.is_none();
                line
            },
            line = log_line(&mut stderr, &mut stderr_line), if !stderr_closed => {
                let line = line?;
                stderr_closed = line.is_none();
                line
            },
        };
        if let Some(line) = line {
            let entry = serde_json::from_str::<serde_json::Value>(&line).ok();
            let message = entry
                .as_ref()
                .and_then(|entry| entry.get("message"))
                .and_then(|message| message.as_str())
                .unwrap_or(&line);
            if origin.is_none() {
                origin = quick_origin(message);
            }
            registered |= message.contains("Registered tunnel connection");
            // Dependency output is consumed, not forwarded: it may include
            // credentials and private path identifiers as structured fields.
        }
        if registered && origin.is_some() && ready.is_some() {
            if let Some(status) = child.try_wait()? {
                bail!("public tunnel exited: {status}");
            }
            let _ = ready.take().unwrap().send(origin.take().unwrap());
        }
    }
}

async fn log_line(
    reader: &mut (impl tokio::io::AsyncBufRead + Unpin),
    line: &mut Vec<u8>,
) -> Result<Option<String>> {
    loop {
        let buffer = reader.fill_buf().await?;
        if buffer.is_empty() {
            return if line.is_empty() {
                Ok(None)
            } else {
                Ok(Some(
                    String::from_utf8_lossy(&std::mem::take(line)).into_owned(),
                ))
            };
        }
        let end = buffer
            .iter()
            .position(|byte| *byte == b'\n')
            .map(|end| end + 1);
        let length = end.unwrap_or(buffer.len());
        if line.len() + length > MAX_LOG_LINE {
            bail!("public tunnel output line exceeds limit");
        }
        line.extend_from_slice(&buffer[..length]);
        reader.consume(length);
        if end.is_some() {
            return Ok(Some(
                String::from_utf8_lossy(&std::mem::take(line)).into_owned(),
            ));
        }
    }
}

fn quick_origin(message: &str) -> Option<String> {
    message.split_ascii_whitespace().find_map(quick_tunnel_origin)
}

pub(super) fn quick_tunnel_origin(address: &str) -> Option<String> {
    let url = Url::parse(address).ok()?;
    let label = url.host_str()?.strip_suffix(".trycloudflare.com")?;
    if url.scheme() != "https"
        || label.is_empty()
        || !label
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(url.origin().ascii_serialization())
}

struct TemporaryConfig(PathBuf);
impl TemporaryConfig {
    fn new() -> Result<Self> {
        let path = std::env::temp_dir().join(format!("piik-quick-tunnel-{}.yml", Uuid::new_v4()));
        let config = Self(path);
        std::fs::write(&config.0, "metrics: 127.0.0.1:0\n")
            .context("public tunnel configuration could not be created")?;
        Ok(config)
    }
}
impl Drop for TemporaryConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A child that behaves as the tunnel program does toward its owner, and touches no network: it
/// prints the address it finds in a file and a registered connection, then lives until told to end.
#[cfg(test)]
pub(super) mod stand_in {
    use std::path::{Path, PathBuf};

    #[cfg(windows)]
    const NAME: &str = "tunnel.cmd";
    #[cfg(windows)]
    const SCRIPT: &str = "@echo off\r\n\
        set /p origin=<\"%~dp0origin.txt\"\r\n\
        echo {\"message\":\"%origin%\"}\r\n\
        echo {\"message\":\"Registered tunnel connection\"}\r\n\
        :wait\r\n\
        if exist \"%~dp0end.txt\" goto end\r\n\
        waitfor /t 1 piik-tunnel-stand-in >nul 2>nul\r\n\
        goto wait\r\n\
        :end\r\n\
        del \"%~dp0end.txt\"\r\n\
        exit /b 3\r\n";
    #[cfg(not(windows))]
    const NAME: &str = "tunnel.sh";
    #[cfg(not(windows))]
    const SCRIPT: &str = "#!/bin/sh\n\
        dir=$(dirname \"$0\")\n\
        printf '{\"message\":\"%s\"}\\n{\"message\":\"Registered tunnel connection\"}\\n' \"$(cat \"$dir/origin.txt\")\"\n\
        while [ ! -e \"$dir/end.txt\" ]; do sleep 0.05; done\n\
        rm \"$dir/end.txt\"\n\
        exit 3\n";

    /// The program, in a directory of its own, with the address its next start will print.
    pub fn create(directory: &Path, label: &str) -> PathBuf {
        let program = directory.join(NAME);
        std::fs::write(&program, SCRIPT).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        next(directory, label);
        program
    }

    pub fn origin(label: &str) -> String {
        format!("https://{label}.trycloudflare.com")
    }

    /// The address the next start prints.
    pub fn next(directory: &Path, label: &str) {
        std::fs::write(directory.join("origin.txt"), origin(label)).unwrap();
    }

    /// The running child exits by itself, as a carrier that is lost does.
    pub fn end(directory: &Path) {
        std::fs::write(directory.join("end.txt"), "").unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn next(link: &mut Link) -> Address {
        timeout(Duration::from_secs(20), link.changed()).await.expect("the address changes")
    }

    #[tokio::test]
    async fn a_lost_address_is_replaced_once_and_then_only_when_asked() {
        let directory = tempfile::tempdir().unwrap();
        let program = stand_in::create(directory.path(), "first-address");
        let local = "http://127.0.0.1:8790";
        let tunnel = start(&program, local, std::future::pending()).await.unwrap();
        assert_eq!(tunnel.origin(), stand_in::origin("first-address"));
        let mut link = Link::published(program, local.into(), tunnel);

        // Lost: another is acquired without being asked, and it is a different address.
        stand_in::next(directory.path(), "second-address");
        stand_in::end(directory.path());
        assert_eq!(next(&mut link).await, Address::Acquiring);
        assert_eq!(next(&mut link).await, Address::Published(stand_in::origin("second-address")));

        // Lost again: nothing is acquired, and nothing changes until the person asks.
        stand_in::next(directory.path(), "third-address");
        stand_in::end(directory.path());
        assert_eq!(next(&mut link).await, Address::Unavailable("tunnel-exited"));
        assert!(timeout(Duration::from_millis(300), link.changed()).await.is_err());

        // Asked: acquired, with a replacement in hand again for the next loss.
        assert_eq!(link.replace().await, Address::Acquiring);
        assert_eq!(link.replace().await, Address::Acquiring, "asking twice starts one acquisition");
        assert_eq!(next(&mut link).await, Address::Published(stand_in::origin("third-address")));

        // Asked while it works: the working carrier ends first, so two never run for one site.
        stand_in::next(directory.path(), "fourth-address");
        assert_eq!(link.replace().await, Address::Acquiring);
        assert_eq!(next(&mut link).await, Address::Published(stand_in::origin("fourth-address")));
        link.close().await;
    }

    #[tokio::test]
    async fn a_program_that_cannot_start_leaves_no_address_and_a_reason() {
        let directory = tempfile::tempdir().unwrap();
        let program = stand_in::create(directory.path(), "only-address");
        let local = "http://127.0.0.1:8790";
        let tunnel = start(&program, local, std::future::pending()).await.unwrap();
        // The program is gone by the time its replacement is wanted.
        let mut link = Link::published(directory.path().join("missing"), local.into(), tunnel);
        stand_in::end(directory.path());
        assert_eq!(next(&mut link).await, Address::Acquiring);
        assert_eq!(next(&mut link).await, Address::Unavailable("tunnel-unavailable"));
        link.close().await;
    }
}
