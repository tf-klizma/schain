use std::env;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use schain::{display_chain, resolve_chain, ResolveError, Resolution};

const USAGE: &str = "usage: schain [--batch] <path>\n       schain --batch < paths.txt";

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<u8, String> {
    let mut batch = false;
    let mut target: Option<PathBuf> = None;

    for arg in env::args_os().skip(1) {
        let text = arg.to_string_lossy().into_owned();
        match text.as_str() {
            "--batch" => batch = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(0);
            }
            _ if text.starts_with('-') => return Err(format!("unknown option: {text}")),
            _ => {
                if target.replace(PathBuf::from(arg)).is_some() {
                    return Err("expected one path".to_string());
                }
            }
        }
    }

    if batch {
        return run_batch();
    }

    let target = target.ok_or_else(|| USAGE.to_string())?;
    match resolve_chain(&target) {
        Ok(resolution) => {
            print_resolution(&resolution);
            Ok(0)
        }
        Err(error) => {
            report_error(&target, &error);
            Ok(1)
        }
    }
}

fn run_batch() -> Result<u8, String> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut status = 0;
    for line in reader.lines() {
        let line = line.map_err(|error| format!("stdin: {error}"))?;
        let path = line.trim();
        if path.is_empty() {
            continue;
        }
        let target = PathBuf::from(path);
        match resolve_chain(&target) {
            Ok(resolution) => print_resolution(&resolution),
            Err(error) => {
                report_error(&target, &error);
                status = 1;
            }
        }
    }
    Ok(status)
}

fn print_resolution(resolution: &Resolution) {
    println!("final: {}", resolution.final_path.display());
    println!("hops: {}", resolution.hops.len());
    if !resolution.hops.is_empty() {
        println!("chain: {}", display_chain(&resolution.hops));
    }
}

fn report_error(target: &Path, error: &ResolveError) {
    eprintln!("{}: {}", target.display(), error);
}
