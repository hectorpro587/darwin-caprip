use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// Where the external checkouts and artifacts live.
///
/// Everything is overridable so the tool works from any clone:
/// `HAKIOS_DIR`, `OPENCORE_DIR`, `XNU_SRC`, `TRACKER_CLI`, `NODE`, `XL`, `CAPRIP_REPO`.
#[derive(Debug, Clone)]
pub struct Paths {
    pub repo: PathBuf,
    pub hakios: PathBuf,
    pub opencore: PathBuf,
    pub xnu: PathBuf,
    pub tracker_cli: PathBuf,
    pub node: PathBuf,
    pub device: String,
}

impl Paths {
    pub fn discover(device: String) -> Result<Self> {
        let home = dirs::home_dir().context("cannot find the home directory")?;

        let repo = env_path("CAPRIP_REPO")
            .or_else(|| {
                let cwd = std::env::current_dir().ok()?;
                if cwd.join("tools/caprip-debug/Cargo.toml").is_file() {
                    Some(cwd)
                } else {
                    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
                    manifest.parent()?.parent().map(Path::to_path_buf)
                }
            })
            .unwrap_or_else(|| home.clone());

        let hakios = env_path("HAKIOS_DIR").unwrap_or_else(|| home.join("hakios-xnu-kernel"));
        let opencore = env_path("OPENCORE_DIR").unwrap_or_else(|| home.join("xnu-opencore"));
        let xnu = env_path("XNU_SRC").unwrap_or_else(|| home.join("xnu-12377-hakios"));
        let tracker_cli =
            env_path("TRACKER_CLI").unwrap_or_else(|| home.join(".local/share/iosonand/cli.mjs"));

        let node = env_path("NODE")
            .filter(|p| p.is_file())
            .or_else(|| {
                let p = home.join(".local/opt/node-v22.14.0-linux-x64/bin/node");
                p.is_file().then_some(p)
            })
            .or_else(|| which::which("node").ok())
            .unwrap_or_else(|| PathBuf::from("node"));

        Ok(Self {
            repo,
            hakios,
            opencore,
            xnu,
            tracker_cli,
            node,
            device,
        })
    }

    pub fn device_dir(&self) -> PathBuf {
        self.opencore.join("out").join(&self.device)
    }

    pub fn efi(&self) -> PathBuf {
        self.device_dir().join("EFI")
    }

    pub fn boot_img(&self) -> PathBuf {
        self.device_dir().join("boot.img")
    }

    pub fn dump(&self) -> PathBuf {
        self.device_dir().join("dump")
    }

    pub fn logs(&self) -> PathBuf {
        self.device_dir().join("logs")
    }

    pub fn loader(&self) -> PathBuf {
        self.hakios.join("arch/arm64/boot/loader.efi")
    }

    pub fn kernel(&self) -> PathBuf {
        self.xnu
            .join("BUILD/obj/DEVELOPMENT_ARM64_BCM2837/mach.development.bcm2837")
    }

    pub fn board_dir(&self) -> PathBuf {
        self.hakios.join("arch/arm64/boot/dts").join(&self.device)
    }

    pub fn opencore_script(&self) -> PathBuf {
        self.opencore.join("opencore")
    }

    pub fn xl_script(&self) -> PathBuf {
        if let Some(p) = env_path("XL") {
            return p;
        }
        let local = self.repo.join("xl");
        if local.is_file() {
            return local;
        }
        dirs::home_dir()
            .unwrap_or_default()
            .join("darwin-renoir2/xl")
    }

    pub fn firmware_dir(&self) -> PathBuf {
        self.repo.join("firmware").join(&self.device)
    }
}

pub fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}
