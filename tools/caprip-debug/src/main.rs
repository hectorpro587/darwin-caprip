//! `caprip-debug`: one CLI for the Darwin port on the motorola moto g(30) (`caprip`).
//!
//! It wraps the tools that already exist (adb, fastboot, HakiOS OpenCore, the HakiOS build
//! scripts, the iOSOnAnd tracker CLI) and never flashes, erases, unlocks or repartitions the
//! phone. Every boot path is RAM-only (`fastboot boot`).

mod cli;
mod commands;
mod device;
mod paths;
mod redact;
mod util;

use clap::Parser;
use tracing_subscriber::EnvFilter;

fn main() {
    let args = cli::Cli::parse();
    init_tracing(args.verbose);
    if let Err(err) = commands::dispatch(args) {
        eprintln!("caprip-debug: {err:#}");
        std::process::exit(1);
    }
}

fn init_tracing(verbose: u8) {
    let default = match verbose {
        0 => "warn",
        1 => "info",
        _ => "debug",
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}
