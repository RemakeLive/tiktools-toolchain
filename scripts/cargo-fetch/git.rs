// Cargo for Windows needs a native executable on PATH. Keep the fetch policy
// shared with Linux, and limit the override to the locked fetch step.
use std::{env, ffi::OsString, process::Command};

fn depth_position(args: &[OsString]) -> Option<usize> {
    let mut i = 0;
    while args.get(i)? == "-c" {
        i += 2;
    }
    if args.get(i)? != "fetch" || args.len() < i + 3 {
        return None;
    }
    let url = args[args.len() - 2].to_str()?;
    if !matches!(
        url,
        "https://github.com/ubugeeei-prod/vize"
            | "https://github.com/oxc-project/oxc"
            | "https://github.com/oxc-project/oxc.git"
            | "https://github.com/oxc-project/tsrs.git"
            | "https://github.com/microsoft/TypeScript.git"
    ) {
        return None;
    }
    let (sha, reference) = args
        .last()?
        .to_str()?
        .strip_prefix('+')?
        .split_once(":refs/commit/")?;
    (sha == reference && sha.len() == 40 && sha.bytes().all(|c| c.is_ascii_hexdigit()))
        .then_some(i + 1)
}

fn main() -> std::io::Result<()> {
    let git = env::var_os("TOOLCHAIN_REAL_GIT").expect("Missing absolute path to Git");
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let Some(pos) = depth_position(&args) {
        eprintln!(
            "Fetching locked source at depth one: {}",
            args[args.len() - 2].to_string_lossy()
        );
        let status = Command::new(&git)
            .args(&args[..pos])
            .arg("--depth=1")
            .args(&args[pos..])
            .status()?;
        if status.success() {
            return Ok(());
        }
        eprintln!("Shallow fetch failed. Retrying the original locked request.");
    }
    let status = Command::new(git).args(args).status()?;
    std::process::exit(status.code().unwrap_or(1))
}
