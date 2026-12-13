use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "caprip-debug",
    version,
    about = "One debug CLI for the Darwin port on the motorola moto g(30) (caprip)",
    long_about = "One debug CLI for the Darwin port on the motorola moto g(30) (caprip).\n\n\
                  It wraps adb, fastboot, HakiOS OpenCore, the HakiOS build scripts and the\n\
                  iOSOnAnd tracker. It never flashes, erases, unlocks or repartitions the\n\
                  phone: boot is RAM-only (fastboot boot)."
)]
pub struct Cli {
    /// More output (-v, -vv)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Device folder name under opencore/out
    #[arg(
        long = "device",
        global = true,
        env = "CAPRIP_DEVICE",
        default_value = "caprip"
    )]
    pub device_name: String,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check host tools, checkouts, artifacts and the phone
    Doctor {
        /// Exit non-zero when a host tool is missing
        #[arg(long)]
        strict: bool,
    },

    /// Show the phone's properties (never the serial)
    Device {
        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },

    /// One-screen summary of the port
    Status,

    /// Boot an image from RAM (never flashes); asks unless --yes
    Boot {
        /// Boot this image instead of packing the EFI (fastboot boot)
        #[arg(long)]
        image: Option<PathBuf>,
        /// Seconds before the kernel returns to the loader
        #[arg(long, default_value_t = 120)]
        secs: u64,
        /// Skip caprip-debug's own prompt (OpenCore still asks)
        #[arg(long)]
        yes: bool,
    },

    /// Run the kernel through the resident loader and bring the log back
    Run {
        /// Seconds to run
        #[arg(long, default_value_t = 60)]
        secs: u64,
    },

    /// Read the logdump log (needs root); --follow polls it
    Log {
        /// Keep reading and print the newest log every few seconds
        #[arg(long)]
        follow: bool,
        /// Copy the newest log to this path
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Capture and decode the last boot log (op10tool bootlog)
    BootLog {
        /// Hosted boot under Android: use oneios-tool phone log instead
        #[arg(long)]
        hosted: bool,
        /// Arguments for op10tool bootlog or oneios-tool phone log
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Fetch and symbolize the last panic (op10tool bootlog or oneios-tool log panic)
    Panic {
        /// Hosted boot under Android: use oneios-tool log panic instead
        #[arg(long)]
        hosted: bool,
        /// Arguments for the wrapped command
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Command to the negroni USB server (op10tool ctl)
    Ctl {
        /// Arguments for op10tool ctl
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Stage and check images over adb (oneios-tool phone)
    Phone {
        /// Arguments for oneios-tool phone
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Save the phone's framebuffer as a PNG (loader/fastboot)
    Shot {
        /// Output PNG (default: opencore/out/NAME/logs/screen.png)
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// A shell on the phone through the resident loader (USB)
    Shell {
        /// Commands to run instead of an interactive shell
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },

    /// Run the EFI in QEMU
    Qemu {
        /// The phone's own boot: OpenDuet, the loader, the kernel
        #[arg(long)]
        duet: bool,
        /// Stop once the log shows this text
        #[arg(long)]
        until: Option<String>,
        /// Save the screen as a PNG when it is done
        #[arg(long)]
        screenshot: Option<PathBuf>,
        /// Straight past the boot picker
        #[arg(long)]
        no_picker: bool,
    },

    /// Build the loader, kernel and boot image
    Build {
        /// Build the kernel
        #[arg(long)]
        kernel: bool,
        /// Build the UEFI loader
        #[arg(long)]
        loader: bool,
        /// Rebuild the EFI and pack boot.img
        #[arg(long)]
        pack: bool,
        /// All of the above (the default when no flag is given)
        #[arg(long)]
        all: bool,
    },

    /// Dump the phone over adb (read-only; --root for more)
    Dump {
        /// Read with root as well (needs adb root)
        #[arg(long)]
        root: bool,
        /// Output folder
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Copy firmware from a local vendor image/directory (never downloaded, never committed)
    Firmware {
        /// A local directory or .zip with the vendor image
        #[arg(long = "from")]
        from: PathBuf,
        /// Output folder (default: firmware/NAME, gitignored)
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Bundle logs, screenshots, device info and hashes
    Collect {
        /// Output folder
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Passthrough to the iOSOnAnd tracker CLI
    Tracker {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Passthrough to HakiOS OpenCore
    Opencore {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Passthrough to the legacy xl loader tool
    Xl {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Passthrough to op10tool (iOSPlus10)
    Op10 {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Passthrough to oneios-tool (OneiOS)
    Oneios {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}
