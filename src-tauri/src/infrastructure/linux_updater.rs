use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, Runtime};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Tipo de paquete nativo de Linux soportado por el instalador dedicado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxPackageKind {
    Rpm,
    Deb,
}

impl LinuxPackageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rpm => "rpm",
            Self::Deb => "deb",
        }
    }

    pub fn extension(self) -> &'static str {
        self.as_str()
    }

    pub fn validate_magic(self, bytes: &[u8]) -> Result<(), String> {
        let valid = match self {
            Self::Rpm => bytes.starts_with(&[0xED, 0xAB, 0xEE, 0xDB]),
            Self::Deb => bytes.starts_with(b"!<arch>\n"),
        };
        if valid {
            Ok(())
        } else {
            Err(format!(
                "Downloaded update is not a valid .{} package.",
                self.extension()
            ))
        }
    }

    pub fn build_install_command(self, pkg_path: &Path) -> (&'static str, Vec<OsString>) {
        match self {
            // La integridad del .rpm ya fue validada criptograficamente con la clave minisign
            // de Tauri durante `update.download()`. Se pasa `--nosignature` para evitar que
            // RPM 6.x (Fedora 43+) rechace paquetes sin firma OpenPGP adicional.
            Self::Rpm => (
                "rpm",
                vec![
                    OsString::from("-U"),
                    OsString::from("--nosignature"),
                    pkg_path.as_os_str().to_os_string(),
                ],
            ),
            Self::Deb => (
                "dpkg",
                vec![OsString::from("-i"), pkg_path.as_os_str().to_os_string()],
            ),
        }
    }
}

/// Resultado de intentar instalar un paquete nativo en Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxInstallOutcome {
    Installed,
    Cancelled,
}

/// Eventos de descarga compatibles con el esquema de `tauri-plugin-updater`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data")]
pub enum LinuxDownloadEvent {
    #[serde(rename_all = "camelCase")]
    Started { content_length: Option<u64> },
    #[serde(rename_all = "camelCase")]
    Progress { chunk_length: usize },
    Finished,
}

/// Detecta si la app se ejecuto desde una instalacion de paquete `.rpm` o `.deb`.
pub fn detect_linux_package_kind() -> Option<LinuxPackageKind> {
    #[cfg(target_os = "linux")]
    {
        use tauri::utils::config::BundleType;
        use tauri::utils::platform::bundle_type;

        match bundle_type() {
            Some(BundleType::Rpm) => Some(LinuxPackageKind::Rpm),
            Some(BundleType::Deb) => Some(LinuxPackageKind::Deb),
            _ => None,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Indica si el sistema actual es una distribucion basada en rpm-ostree / inmutable.
pub fn is_ostree_immutable_system() -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new("/run/ostree-booted").exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn first_meaningful_line(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToString::to_string)
}

/// Clasifica el codigo de salida y salida estandar/error de `pkexec`.
pub fn classify_pkexec_output(
    status_code: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<LinuxInstallOutcome, String> {
    match status_code {
        Some(0) => Ok(LinuxInstallOutcome::Installed),
        Some(126) => Ok(LinuxInstallOutcome::Cancelled),
        other => {
            if let Some(detail) = first_meaningful_line(stderr).or_else(|| first_meaningful_line(stdout))
            {
                Err(detail)
            } else {
                let code_str = other
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                Err(format!("Package installation failed (exit code {code_str})"))
            }
        }
    }
}

/// Guarda temporalmente el paquete descargado y lo elimina automaticamente al salir de ambito.
pub struct TempPackageGuard {
    dir: PathBuf,
    pkg_path: PathBuf,
}

impl TempPackageGuard {
    pub fn write(kind: LinuxPackageKind, bytes: &[u8]) -> Result<Self, String> {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ffbridge_{}_update_{}_{}",
            kind.extension(),
            std::process::id(),
            seq
        ));
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create temporary update directory: {e}"))?;

        let pkg_path = dir.join(format!("package.{}", kind.extension()));
        if let Err(e) = std::fs::write(&pkg_path, bytes) {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(format!("Failed to write update package to disk: {e}"));
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
            let _ = std::fs::set_permissions(&pkg_path, std::fs::Permissions::from_mode(0o644));
        }

        Ok(Self { dir, pkg_path })
    }

    pub fn path(&self) -> &Path {
        &self.pkg_path
    }
}

impl Drop for TempPackageGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[cfg(target_os = "linux")]
fn prompt_password_graphically() -> Result<Option<String>, String> {
    use std::process::Command;

    match Command::new("zenity")
        .args([
            "--password",
            "--title=Authentication Required",
            "--text=Enter your password to install the update:",
        ])
        .output()
    {
        Ok(output) if output.status.success() => {
            return Ok(Some(
                String::from_utf8_lossy(&output.stdout).trim().to_string(),
            ));
        }
        Ok(_) => return Ok(None),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("Failed to launch zenity: {err}")),
    }

    match Command::new("kdialog")
        .args(["--password", "Enter your password to install the update:"])
        .output()
    {
        Ok(output) if output.status.success() => Ok(Some(
            String::from_utf8_lossy(&output.stdout).trim().to_string(),
        )),
        Ok(_) => Ok(None),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Err(
            "Neither pkexec nor a graphical authentication dialog (zenity/kdialog) was found."
                .to_string(),
        ),
        Err(err) => Err(format!("Failed to launch kdialog: {err}")),
    }
}

#[cfg(target_os = "linux")]
fn run_linux_package_install(
    kind: LinuxPackageKind,
    pkg_path: &Path,
) -> Result<LinuxInstallOutcome, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let (cmd, args) = kind.build_install_command(pkg_path);

    match Command::new("pkexec").arg(cmd).args(&args).output() {
        Ok(output) => {
            return classify_pkexec_output(output.status.code(), &output.stdout, &output.stderr);
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("Failed to launch pkexec: {err}")),
    }

    let Some(password) = prompt_password_graphically()? else {
        return Ok(LinuxInstallOutcome::Cancelled);
    };

    let mut child = Command::new("sudo")
        .arg("-S")
        .arg(cmd)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch sudo: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{password}");
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Failed to wait for sudo installer: {e}"))?;

    if output.status.success() {
        Ok(LinuxInstallOutcome::Installed)
    } else if let Some(detail) =
        first_meaningful_line(&output.stderr).or_else(|| first_meaningful_line(&output.stdout))
    {
        Err(detail)
    } else {
        let code_str = output
            .status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "unknown".to_string());
        Err(format!("Package installation failed (exit code {code_str})"))
    }
}

/// Descarga, verifica criptograficamente con `minisign` e instala un paquete `.rpm` o `.deb` en Linux.
#[cfg(target_os = "linux")]
pub async fn install_verified_linux_package<R: Runtime>(
    app: &AppHandle<R>,
    on_event: Channel<LinuxDownloadEvent>,
) -> Result<LinuxInstallOutcome, String> {
    use tauri_plugin_updater::UpdaterExt;

    let kind = detect_linux_package_kind().ok_or_else(|| {
        "Current installation is not a system .rpm or .deb package.".to_string()
    })?;

    if kind == LinuxPackageKind::Rpm && is_ostree_immutable_system() {
        return Err(
            "Immutable Linux system (rpm-ostree) detected. Download the new package from GitHub Releases and apply it with rpm-ostree."
                .to_string(),
        );
    }

    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "No update available.".to_string())?;

    let mut first_chunk = true;
    let bytes = update
        .download(
            |chunk_length, content_length| {
                if first_chunk {
                    first_chunk = false;
                    let _ = on_event.send(LinuxDownloadEvent::Started { content_length });
                }
                let _ = on_event.send(LinuxDownloadEvent::Progress { chunk_length });
            },
            || {
                let _ = on_event.send(LinuxDownloadEvent::Finished);
            },
        )
        .await
        .map_err(|e| e.to_string())?;

    kind.validate_magic(&bytes)?;
    let guard = TempPackageGuard::write(kind, &bytes)?;

    tauri::async_runtime::spawn_blocking(move || run_linux_package_install(kind, guard.path()))
        .await
        .map_err(|e| format!("Update installer task failed: {e}"))?
}

#[cfg(not(target_os = "linux"))]
pub async fn install_verified_linux_package<R: Runtime>(
    _app: &AppHandle<R>,
    _on_event: Channel<LinuxDownloadEvent>,
) -> Result<LinuxInstallOutcome, String> {
    Err("Unsupported OS".to_string())
}
