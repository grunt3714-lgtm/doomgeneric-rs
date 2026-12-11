//! doom-headless: the port's side of the comparison with the C reference.
//!
//!   doom-headless run  CASE OUT WORKDIR
//!   doom-headless wad  CASE OUT
//!   doom-headless math CASE OUT
//!
//! Same arguments, case format and trace format as `doomref`
//! (ref/harness/harness.c, specified in ref/HARNESS.md).
//! Exit code 3 means "this mode is not implemented yet".
#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    debug_assert_eq!(doom::RESX * doom::RESY, 256_000);
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "run" | "wad" | "math" => {
            eprintln!("doom-headless: mode {mode} is not implemented yet");
            ExitCode::from(3)
        }
        _ => {
            eprintln!("usage: doom-headless run CASE OUT WORKDIR | wad CASE OUT | math CASE OUT");
            ExitCode::from(2)
        }
    }
}
