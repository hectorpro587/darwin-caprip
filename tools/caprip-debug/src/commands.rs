use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::cli::{Cli, Command};
use crate::device::{self, DeviceInfo};
use crate::paths::Paths;
use crate::redact::Redactor;
use crate::util;

/// Anything that would write to the phone's partitions. This project is RAM-only.
const FORBIDDEN: &[&str] = &[
    "flash",
    "erase",
    "format",
    "unlock",
    "repartition",
    "wipe",
    "set_active",
    "delete",
    "resize",
];

pub fn dispatch(cli: Cli) -> Result<()> {
    let paths = Paths::discover(cli.device_name)?;
    let redactor = Redactor::new(device::serial());

    match cli.command {
        Command::Doctor { strict } => doctor(&paths, strict),
        Command::Device { json } => show_device(json, &redactor),
        Command::Status => status(&paths, &redactor),
        Command::Boot { image, secs, yes } => boot(&paths, image, secs, yes),
        Command::Run { secs } => run(&paths, secs),
        Command::Log { follow, out } => log(&paths, follow, out),
        Command::BootLog { hosted, args } => boot_log(&paths, hosted, &args),
        Command::Panic { hosted, args } => panic_log(&paths, hosted, &args),
        Command::Ctl { args } => ctl(&paths, &args),
        Command::Phone { args } => phone(&paths, &args),
        Command::Shot { out } => shot(&paths, out),
        Command::Shell { command } => shell(&paths, &command),
        Command::Qemu {
            duet,
            until,
            screenshot,
            no_picker,
        } => qemu(&paths, duet, until, screenshot, no_picker),
        Command::Build {
            kernel,
            loader,
            pack,
            all,
        } => build(&paths, kernel, loader, pack, all),
        Command::Dump { root, out } => dump(&paths, root, out),
        Command::Firmware { from, out } => firmware(&paths, &from, out),
        Command::Collect { out } => collect(&paths, &redactor, out),
        Command::Tracker { args } => tracker(&paths, &args),
        Command::Opencore { args } => opencore(&paths, &args),
        Command::Xl { args } => xl(&paths, &args),
        Command::Op10 { args } => op10(&paths, &args),
        Command::Oneios { args } => oneios(&paths, &args),
    }
}

fn doctor(paths: &Paths, strict: bool) -> Result<()> {
    println!("caprip-debug doctor");

    println!("\nhost tools:");
    let tools = [
        ("adb", "Android platform tools"),
        ("fastboot", "Android platform tools"),
        ("python3", "OpenCore and boards.py"),
        ("dtc", "device tree compiler"),
        ("clang", "loader and kernel"),
        ("ld.lld", "loader link"),
        ("lld-link", "loader PE link"),
        ("ld64.lld", "Mach-O kernel link"),
        ("llvm-objcopy", "Mach-O tools"),
        ("qemu-system-aarch64", "QEMU boot proof"),
        ("cargo", "this CLI"),
        ("gh", "tracker login / GitHub"),
        ("unzip", "firmware extraction"),
    ];
    let mut missing = Vec::new();
    for (tool, why) in tools {
        let ok = util::which_ok(tool);
        println!(
            "  {:<22} {}  ({why})",
            tool,
            if ok { "ok" } else { "MISSING" }
        );
        if !ok {
            missing.push(tool);
        }
    }

    println!("\ncheckouts:");
    for (label, path) in [
        ("HakiOS", &paths.hakios),
        ("OpenCore", &paths.opencore),
        ("XNU build", &paths.xnu),
    ] {
        println!(
            "  {label:<10} {:<52} {}",
            path.display(),
            if path.exists() { "ok" } else { "MISSING" }
        );
    }

    println!("\nartifacts:");
    for (label, path) in [
        ("loader.efi", paths.loader()),
        ("kernel", paths.kernel()),
        ("EFI", paths.efi()),
        ("boot.img", paths.boot_img()),
    ] {
        let state = if path.exists() {
            match fs::metadata(&path) {
                Ok(meta) => format!("ok ({})", util::human_size(meta.len())),
                Err(_) => "ok".to_string(),
            }
        } else {
            "MISSING".to_string()
        };
        println!("  {label:<10} {:<52} {state}", path.display());
    }

    println!("\nphone:");
    if !device::available() {
        println!("  adb is not installed");
    }
    let info = DeviceInfo::collect()?;
    println!("  adb state  {}", info.adb_state);
    if info.adb_state == "device" {
        println!(
            "  model      {} {} ({})",
            info.brand, info.model, info.codename
        );
        println!("  SoC        {} / {}", info.soc, info.platform);
        println!("  root       {}", if info.root { "yes" } else { "no" });
    }

    println!("\nnotes:");
    println!(
        "  - never flashes, erases, unlocks or repartitions; boot is RAM-only (fastboot boot)."
    );
    println!("  - the current loader/kernel may not contain caprip; run `caprip-debug status`.");
    println!(
        "  - firmware is never downloaded; `caprip-debug firmware --from DIR` copies local files only."
    );

    if strict && !missing.is_empty() {
        bail!("missing host tools: {}", missing.join(", "));
    }
    Ok(())
}

fn show_device(json: bool, redactor: &Redactor) -> Result<()> {
    let info = DeviceInfo::collect()?;
    if json {
        let text = serde_json::to_string_pretty(&info)?;
        println!("{}", redactor.redact(&text));
        return Ok(());
    }
    if info.adb_state != "device" {
        println!("phone: adb state is {}", info.adb_state);
        println!("connect it with USB debugging on, then run `caprip-debug device` again");
        return Ok(());
    }
    println!("brand       {}", info.brand);
    println!("model       {}", info.model);
    println!("codename    {}", info.codename);
    println!("SoC         {} ({})", info.soc, info.platform);
    println!("ABI         {}", info.abi);
    println!("Android     {} (SDK {})", info.android, info.sdk);
    println!("build       {}", info.build);
    println!(
        "bootloader  {} (verified boot {}, flash locked {})",
        info.bootloader, info.verified_boot, info.flash_locked
    );
    println!("root        {}", if info.root { "yes" } else { "no" });
    println!("display     {} @ {} dpi", info.display, info.density);
    if let Some(kb) = info.memory_kb {
        println!("memory      {} MiB", kb / 1024);
    }
    Ok(())
}

fn status(paths: &Paths, redactor: &Redactor) -> Result<()> {
    println!("Darwin on the moto g(30) (caprip)");

    let info = DeviceInfo::collect()?;
    println!("\nphone:");
    if info.adb_state == "device" {
        println!("  {}", info.summary());
        println!(
            "  root {}",
            if info.root {
                "yes"
            } else {
                "no (USB logs via `run`/`shell`; logdump needs root)"
            }
        );
    } else {
        println!("  adb state: {}", info.adb_state);
    }

    println!("\nimage:");
    let image = paths.boot_img();
    if image.exists() {
        let meta = fs::metadata(&image)?;
        println!("  {} ({})", image.display(), util::human_size(meta.len()));
        println!("  sha256 {}", util::sha256_file(&image)?);
    } else {
        println!("  missing: {}", image.display());
    }

    println!("\ndevice package:");
    let board = paths.board_dir();
    println!(
        "  {} {}",
        board.display(),
        if board.join("board.dts").is_file() {
            "ok"
        } else {
            "MISSING (run `caprip-debug build --pack` or sync it)"
        }
    );

    println!("\nloader / kernel:");
    for (label, path) in [("loader.efi", paths.loader()), ("kernel", paths.kernel())] {
        if path.is_file() {
            println!(
                "  {label:<10} {}  {}",
                path.display(),
                if util::contains_bytes(&path, b"caprip") {
                    "names caprip"
                } else {
                    "does NOT name caprip (built before the package: rebuild)"
                }
            );
        } else {
            println!("  {label:<10} missing: {}", path.display());
        }
    }
    let ramdisk = paths.efi().join("OC/RamDisk/root.img");
    match fs::metadata(&ramdisk) {
        Ok(meta) => println!(
            "  RAM disk   {}  ok ({})",
            ramdisk.display(),
            util::human_size(meta.len())
        ),
        Err(_) => println!(
            "  RAM disk   missing: {} (the kernel stops at root mount)",
            ramdisk.display()
        ),
    }

    println!("\nEFI:");
    let config = paths.efi().join("OC/config.plist");
    if config.exists() {
        let text = fs::read_to_string(&config)?;
        let args = boot_args(&text).unwrap_or_else(|| "(not found)".to_string());
        println!("  {}", config.display());
        println!("  boot-args: {}", redactor.redact(&args));
    } else {
        println!("  missing: {}", config.display());
    }

    println!("\nlast log:");
    if let Some(log) = util::newest_file(&paths.logs(), ".log") {
        println!("  {}", log.display());
    } else {
        println!("  none under {}", paths.logs().display());
    }
    Ok(())
}

fn boot_args(plist: &str) -> Option<String> {
    let re = regex::Regex::new(r"(?s)<key>boot-args</key>\s*<string>(.*?)</string>").ok()?;
    re.captures(plist).map(|captures| captures[1].to_string())
}

fn boot(paths: &Paths, image: Option<PathBuf>, secs: u64, yes: bool) -> Result<()> {
    if let Some(image) = image {
        let image = image
            .canonicalize()
            .with_context(|| format!("no such image: {}", image.display()))?;
        println!(
            "about to run (RAM only, nothing is flashed):\n  fastboot boot {}",
            image.display()
        );
        if !yes && !util::confirm("boot it now?")? {
            println!("not started");
            return Ok(());
        }
        util::run_inherit(
            "fastboot",
            &["boot", image.to_string_lossy().as_ref()],
            None,
            &[],
        )?;
        return Ok(());
    }

    let efi = paths.efi();
    if !efi.is_dir() {
        bail!(
            "no EFI folder at {} (run `caprip-debug build --pack`)",
            efi.display()
        );
    }
    let script = paths.opencore_script();
    if !script.is_file() {
        bail!("no OpenCore script at {}", script.display());
    }
    println!(
        "about to run (RAM only, nothing is flashed):\n  {} boot {} --secs {secs}",
        script.display(),
        efi.display()
    );
    println!("OpenCore asks once more before it sends the image.");
    if !yes && !util::confirm("continue?")? {
        println!("not started");
        return Ok(());
    }
    let secs = secs.to_string();
    util::run_inherit(
        script.to_string_lossy().as_ref(),
        &["boot", efi.to_string_lossy().as_ref(), "--secs", &secs],
        Some(&paths.opencore),
        &[],
    )?;
    Ok(())
}

fn run(paths: &Paths, secs: u64) -> Result<()> {
    let efi = paths.efi();
    let script = paths.opencore_script();
    let secs = secs.to_string();
    util::run_inherit(
        script.to_string_lossy().as_ref(),
        &["run", efi.to_string_lossy().as_ref(), "--secs", &secs],
        Some(&paths.opencore),
        &[],
    )?;
    Ok(())
}

fn log(paths: &Paths, follow: bool, out: Option<PathBuf>) -> Result<()> {
    let info = DeviceInfo::collect()?;
    if !info.root {
        eprintln!(
            "warning: the phone has no root; `opencore log` reads the logdump partition and will fail.\n\
             Use `caprip-debug run` for USB logs."
        );
    }
    let dir = paths.device_dir();
    let script = paths.opencore_script();
    loop {
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &["log", dir.to_string_lossy().as_ref()],
            Some(&paths.opencore),
            &[],
        )?;
        if let Some(source) = util::newest_file(&paths.logs(), ".log") {
            let target = out.clone().unwrap_or_else(|| paths.logs().join("last.log"));
            if source != target {
                util::copy_file(&source, &target)?;
            }
            println!("log: {}", target.display());
        }
        if !follow {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    Ok(())
}

fn shot(paths: &Paths, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| paths.logs().join("screen.png"));
    let screen = util::run("fastboot", &["getvar", "screen"], None, &[])?;
    let geometry = screen
        .lines()
        .find_map(|line| line.strip_prefix("screen: "))
        .or_else(|| screen.lines().find_map(|line| line.strip_prefix("screen:")))
        .map(|value| value.trim().to_string())
        .context("fastboot did not report `screen`; is the phone in the loader/fastboot?")?;
    let parts: Vec<u32> = geometry
        .split('x')
        .filter_map(|part| part.parse().ok())
        .collect();
    if parts.len() < 2 {
        bail!("unexpected screen geometry: {geometry}");
    }
    let (width, height) = (parts[0], parts[1]);
    let stride = parts.get(2).copied().unwrap_or(width);

    let staged = tempfile::NamedTempFile::new()?;
    util::run_inherit(
        "fastboot",
        &["oem", "screenshot"],
        None,
        &[("FB_TIMEOUT", "60")],
    )?;
    util::run_inherit(
        "fastboot",
        &["get_staged", staged.path().to_string_lossy().as_ref()],
        None,
        &[("FB_TIMEOUT", "60")],
    )?;
    let raw = fs::read(staged.path())?;
    bgrx_to_png(&raw, width, height, stride, &out)?;
    println!(
        "screenshot: {} ({width}x{height}, stride {stride})",
        out.display()
    );
    Ok(())
}

fn bgrx_to_png(raw: &[u8], width: u32, height: u32, stride: u32, out: &Path) -> Result<()> {
    if stride < width * 4 {
        bail!(
            "stride {stride} is smaller than one {width}-pixel row ({} bytes)",
            width * 4
        );
    }
    let needed = stride as usize * height as usize;
    if raw.len() < needed {
        bail!(
            "framebuffer is {} bytes, expected at least {needed}",
            raw.len()
        );
    }
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        let mut rgb = Vec::with_capacity(width as usize * height as usize * 3);
        for y in 0..height as usize {
            let start = y * stride as usize;
            let row = &raw[start..start + width as usize * 4];
            for pixel in row.chunks_exact(4) {
                rgb.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
            }
        }
        writer.write_image_data(&rgb)?;
    }
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out, png_bytes)?;
    Ok(())
}

fn shell(paths: &Paths, command: &[String]) -> Result<()> {
    let efi = paths.efi();
    let script = paths.opencore_script();
    let efi = efi.to_string_lossy();
    if command.is_empty() {
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &["shell", efi.as_ref(), "--via", "usb"],
            Some(&paths.opencore),
            &[],
        )?;
    } else {
        let mut args: Vec<&str> = vec!["exec", efi.as_ref(), "--via", "usb"];
        for item in command {
            args.push(item);
        }
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &args,
            Some(&paths.opencore),
            &[],
        )?;
    }
    Ok(())
}

fn qemu(
    paths: &Paths,
    duet: bool,
    until: Option<String>,
    screenshot: Option<PathBuf>,
    no_picker: bool,
) -> Result<()> {
    let script = paths.opencore_script();
    let mut args: Vec<String> = vec![
        "qemu".to_string(),
        paths.efi().to_string_lossy().into_owned(),
    ];
    if duet {
        args.push("--duet".to_string());
    }
    if no_picker {
        args.push("--no-picker".to_string());
    }
    if let Some(until) = until {
        args.push("--until".to_string());
        args.push(until);
    }
    if let Some(screenshot) = screenshot {
        args.push("--screenshot".to_string());
        args.push(screenshot.to_string_lossy().into_owned());
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(
        script.to_string_lossy().as_ref(),
        &refs,
        Some(&paths.opencore),
        &[],
    )?;
    Ok(())
}

fn build(paths: &Paths, kernel: bool, loader: bool, pack: bool, all: bool) -> Result<()> {
    let do_all = all || (!kernel && !loader && !pack);

    let llvm = util::llvm_dir().map(|dir| dir.to_string_lossy().into_owned());
    let mut kernel_env: Vec<(&str, &str)> = vec![("TOOLCHAIN", "llvm")];
    if let Some(dir) = llvm.as_deref() {
        kernel_env.push(("XNU_CLANG_DIR", dir));
    }

    if do_all || loader || kernel {
        println!("boards.py gen");
        util::run_inherit(
            "python3",
            &["tools/boards.py", "gen"],
            Some(&paths.hakios),
            &[],
        )?;
    }

    if do_all || loader {
        println!("loader build");
        util::run_inherit(
            "bash",
            &["arch/arm64/boot/build.sh"],
            Some(&paths.hakios),
            &kernel_env,
        )?;
    }

    if do_all || kernel {
        println!("kernel build (long)");
        let jobs = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .to_string();
        util::run_inherit(
            "bash",
            &["kernel/build.sh", "-j", jobs.as_str()],
            Some(&paths.hakios),
            &kernel_env,
        )?;
    }

    if do_all || pack {
        println!("opencore build + validate + pack");
        let script = paths.opencore_script();
        let dump = paths.dump();
        if !dump.is_dir() {
            bail!(
                "no dump at {}; run `caprip-debug dump` first",
                dump.display()
            );
        }
        let efi = paths.efi();
        let boot_img = paths.boot_img();
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &[
                "build",
                dump.to_string_lossy().as_ref(),
                "--hakios",
                paths.hakios.to_string_lossy().as_ref(),
            ],
            Some(&paths.opencore),
            &[],
        )?;
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &["validate", efi.to_string_lossy().as_ref()],
            Some(&paths.opencore),
            &[],
        )?;
        util::run_inherit(
            script.to_string_lossy().as_ref(),
            &[
                "pack",
                efi.to_string_lossy().as_ref(),
                "-o",
                boot_img.to_string_lossy().as_ref(),
            ],
            Some(&paths.opencore),
            &[],
        )?;
    }
    Ok(())
}

fn dump(paths: &Paths, root: bool, out: Option<PathBuf>) -> Result<()> {
    if root {
        println!("note: --root reads more from the phone (read-only) and needs adb root.");
    }
    let script = paths.opencore_script();
    let mut args: Vec<String> = vec!["dump".to_string()];
    if root {
        args.push("--root".to_string());
    }
    if let Some(out) = out {
        args.push("-o".to_string());
        args.push(out.to_string_lossy().into_owned());
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(
        script.to_string_lossy().as_ref(),
        &refs,
        Some(&paths.opencore),
        &[],
    )?;
    Ok(())
}

fn firmware(paths: &Paths, from: &Path, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| paths.firmware_dir());
    fs::create_dir_all(&out)?;
    let source = from
        .canonicalize()
        .with_context(|| format!("no such path: {}", from.display()))?;

    if source.is_dir() {
        let count = copy_firmware_tree(&source, &out)?;
        println!(
            "copied {count} files from {} to {}",
            source.display(),
            out.display()
        );
    } else if source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        if !util::which_ok("unzip") {
            bail!(
                "unzip is not installed; unpack {} yourself and pass the directory",
                source.display()
            );
        }
        let temp = tempfile::tempdir()?;
        util::run_inherit(
            "unzip",
            &[
                "-q",
                "-o",
                source.to_string_lossy().as_ref(),
                "-d",
                temp.path().to_string_lossy().as_ref(),
            ],
            None,
            &[],
        )?;
        let count = copy_firmware_tree(temp.path(), &out)?;
        println!(
            "extracted {count} files from {} to {}",
            source.display(),
            out.display()
        );
    } else {
        bail!(
            "{} is neither a directory nor a .zip; pass an unpacked vendor image directory",
            source.display()
        );
    }

    println!(
        "firmware is local only: {} is gitignored and must never be committed",
        out.display()
    );
    Ok(())
}

fn copy_firmware_tree(source: &Path, destination: &Path) -> Result<usize> {
    let mut count = 0;
    let mut stack = vec![source.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !interesting_firmware(&name) {
                continue;
            }
            let relative = path.strip_prefix(source).unwrap_or(&path);
            util::copy_file(&path, &destination.join(relative))?;
            count += 1;
        }
    }
    Ok(count)
}

fn interesting_firmware(name: &str) -> bool {
    const KEYS: &[&str] = &[
        "a610", "a615", "a660", "adreno", "wcn3990", "wcn6750", "wlan", "wifi", "adsp", "wcd937",
        "aw882", "modem", "mba", "mdt", "slpi", "cdsp", "zap", "gmu",
    ];
    if KEYS.iter().any(|key| name.contains(key)) {
        return true;
    }
    let ext = name.rsplit('.').next().unwrap_or("");
    matches!(ext, "mbn" | "mdt" | "bin" | "elf" | "tlv")
        || (ext.len() == 3 && ext.starts_with('b') && ext[1..].chars().all(|c| c.is_ascii_digit()))
}

fn collect(paths: &Paths, redactor: &Redactor, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| paths.logs().join(format!("collect-{}", util::timestamp())));
    fs::create_dir_all(&out)?;

    let info = DeviceInfo::collect()?;
    fs::write(
        out.join("device.json"),
        redactor.redact(&serde_json::to_string_pretty(&info)?),
    )?;

    let mut report = String::new();
    report.push_str(&format!(
        "caprip-debug collect {}\n\n",
        chrono::Local::now().to_rfc3339()
    ));
    report.push_str(&format!("device: {info:?}\n\nimages:\n"));
    for (label, path) in [
        ("loader.efi", paths.loader()),
        ("kernel", paths.kernel()),
        ("boot.img", paths.boot_img()),
    ] {
        if path.exists() {
            report.push_str(&format!(
                "  {label}: {} {}\n",
                util::sha256_file(&path)?,
                path.display()
            ));
        } else {
            report.push_str(&format!("  {label}: missing\n"));
        }
    }
    fs::write(out.join("report.txt"), redactor.redact(&report))?;

    let log = util::newest_file(&paths.logs(), ".log")
        .or_else(|| util::newest_file(&paths.logs(), ".txt"));
    if let Some(log) = log {
        util::copy_file(&log, &out.join("last-log.txt"))?;
    }

    if paths.logs().is_dir() {
        for entry in fs::read_dir(paths.logs())? {
            let path = entry?.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("png") {
                if let Some(name) = path.file_name() {
                    util::copy_file(&path, &out.join(name))?;
                }
            }
        }
    }

    println!("collected into {}", out.display());
    Ok(())
}

fn tracker(paths: &Paths, args: &[String]) -> Result<()> {
    if args.is_empty() {
        bail!("usage: caprip-debug tracker <cli.mjs args...>");
    }
    if !paths.tracker_cli.is_file() {
        bail!(
            "no tracker CLI at {} (set TRACKER_CLI)",
            paths.tracker_cli.display()
        );
    }
    let url = std::env::var("TRACKER_URL")
        .unwrap_or_else(|_| "https://hackios.appaiproxy.com".to_string());
    let cli = paths.tracker_cli.to_string_lossy().into_owned();
    let node = paths.node.to_string_lossy().into_owned();
    let mut full: Vec<&str> = vec![cli.as_str()];
    for item in args {
        full.push(item);
    }
    util::run_inherit(&node, &full, None, &[("TRACKER_URL", &url)])?;
    Ok(())
}

fn opencore(paths: &Paths, args: &[String]) -> Result<()> {
    guard(args)?;
    let script = paths.opencore_script();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(
        script.to_string_lossy().as_ref(),
        &refs,
        Some(&paths.opencore),
        &[],
    )?;
    Ok(())
}

fn xl(paths: &Paths, args: &[String]) -> Result<()> {
    guard(args)?;
    let xl = paths.xl_script();
    if !xl.is_file() {
        bail!("no xl at {} (set XL)", xl.display());
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(xl.to_string_lossy().as_ref(), &refs, xl.parent(), &[])?;
    Ok(())
}

fn op10(paths: &Paths, args: &[String]) -> Result<()> {
    guard(args)?;
    let tool = find_tool(
        paths,
        "op10tool",
        "refs/iOSPlus10/tools/op10tool/target/release/op10tool",
    )
    .context(
        "op10tool not found; build it with:\n  cargo build --release --manifest-path refs/iOSPlus10/tools/op10tool/Cargo.toml",
    )?;
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(tool.to_string_lossy().as_ref(), &refs, None, &[])?;
    Ok(())
}

/// The native boot log is `op10tool bootlog`; a hosted boot under Android uses
/// `oneios-tool phone log`. Both already capture and decode; this only chooses.
fn boot_log(paths: &Paths, hosted: bool, args: &[String]) -> Result<()> {
    let mut full = if hosted {
        vec!["phone".to_string(), "log".to_string()]
    } else {
        vec!["bootlog".to_string()]
    };
    full.extend_from_slice(args);
    if hosted {
        oneios(paths, &full)
    } else {
        op10(paths, &full)
    }
}

/// A panic is a boot log with the panic record; the hosted path has its own
/// `log panic` decoder. Neither is reimplemented here.
fn panic_log(paths: &Paths, hosted: bool, args: &[String]) -> Result<()> {
    let mut full = if hosted {
        vec!["log".to_string(), "panic".to_string()]
    } else {
        let mut v = vec!["bootlog".to_string()];
        if !args
            .iter()
            .any(|arg| arg == "--count" || arg.starts_with("--count="))
        {
            v.push("--count".to_string());
            v.push("1".to_string());
        }
        v
    };
    full.extend_from_slice(args);
    if hosted {
        oneios(paths, &full)
    } else {
        op10(paths, &full)
    }
}

fn ctl(paths: &Paths, args: &[String]) -> Result<()> {
    let mut full = vec!["ctl".to_string()];
    full.extend_from_slice(args);
    op10(paths, &full)
}

fn phone(paths: &Paths, args: &[String]) -> Result<()> {
    let mut full = vec!["phone".to_string()];
    full.extend_from_slice(args);
    oneios(paths, &full)
}

fn oneios(paths: &Paths, args: &[String]) -> Result<()> {
    guard(args)?;
    let tool = find_tool(
        paths,
        "oneios-tool",
        "refs/OneiOS/tools/oneios-tool/target/release/oneios-tool",
    )
    .context(
        "oneios-tool not found; build it with:\n  cargo build --release --manifest-path refs/OneiOS/tools/oneios-tool/Cargo.toml",
    )?;
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    util::run_inherit(tool.to_string_lossy().as_ref(), &refs, None, &[])?;
    Ok(())
}

fn find_tool(paths: &Paths, name: &str, relative: &str) -> Option<PathBuf> {
    if let Ok(path) = which::which(name) {
        return Some(path);
    }
    let path = paths.repo.join(relative);
    path.is_file().then_some(path)
}

fn guard(args: &[String]) -> Result<()> {
    for arg in args {
        let lower = arg.to_ascii_lowercase();
        for forbidden in FORBIDDEN {
            if lower == *forbidden || lower.starts_with(&format!("{forbidden}:")) {
                bail!(
                    "refusing `{arg}`: this project is RAM-only and never flashes, erases, unlocks, or repartitions the phone"
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_partition_writes() {
        for arg in ["flash", "erase", "format", "unlock", "repartition", "wipe"] {
            assert!(guard(&[arg.to_string()]).is_err(), "{arg}");
        }
        assert!(guard(&["boot".to_string()]).is_ok());
        assert!(guard(&["--secs".to_string(), "60".to_string()]).is_ok());
    }
}
