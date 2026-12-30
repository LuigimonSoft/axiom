use std::{
    ffi::OsStr,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

fn read(path: &Path) -> io::Result<Vec<u8>> {
    if !std::fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "regular file required",
        ));
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    // O_NONBLOCK | O_NOFOLLOW on Linux/macOS; final component only.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "linux")]
        options.custom_flags(0x800 | 0x20000);
        #[cfg(target_os = "macos")]
        options.custom_flags(0x4 | 0x100);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "regular file required",
        ));
    }
    let mut bytes = Vec::new();
    file.take(crate::axir::READ_LIMIT as u64)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub(super) fn run() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(2).collect();
    let verb = args.first().map(|s| s.as_os_str()).and_then(OsStr::to_str);
    if verb == Some("--help") && args.len() == 1 {
        println!(
            "Experimental AXIR: axiom axir validate BASE | evaluate BASE INPUT | patch BASE PATCH"
        );
        return ExitCode::SUCCESS;
    }
    let valid = match verb {
        Some("validate") => args.len() == 2,
        Some("evaluate" | "patch") => args.len() == 3,
        _ => false,
    };
    if !valid {
        eprintln!("Usage: axiom axir validate BASE | evaluate BASE INPUT | patch BASE PATCH");
        return ExitCode::from(1);
    }
    let result = (|| -> io::Result<(Vec<u8>, i32)> {
        let base = read(Path::new(&args[1]))?;
        Ok(match verb {
            Some("validate") => crate::axir::response(&base),
            Some("evaluate") => crate::axir::evaluate_request(&base, &read(Path::new(&args[2]))?),
            Some("patch") => crate::axir::patch_request(&base, &read(Path::new(&args[2]))?),
            _ => unreachable!(),
        })
    })();
    let (out, code) = result.unwrap_or_else(|_| {
        eprintln!("axiom axir: input read failed");
        (crate::axir::emergency_response(), 1)
    });
    if io::stdout().lock().write_all(&out).is_err() {
        eprintln!("axiom axir: response write failed");
        return ExitCode::from(1);
    }
    ExitCode::from(code as u8)
}
