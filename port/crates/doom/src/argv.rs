//! `m_argv.c`: command-line parameter helpers.
//!
//! C scans `myargv[1 .. myargc-num_args)` with `strcasecmp` and returns the
//! index of the first match, or 0. `myargv[0]` is the program name and is
//! never a parameter. The harness builds argv as
//! `["doom", "-iwad", <path>, ...case args]`.

use std::path::Path;

/// `M_CheckParmWithArgs`: `check` followed by `num_args` value args.
pub fn check_parm_with_args(argv: &[String], check: &str, num_args: i32) -> usize {
    // for (i = 1; i < myargc - num_args; i++)
    let limit = argv.len() as i64 - i64::from(num_args);
    let mut i = 1i64;
    while i < limit {
        if argv[i as usize].eq_ignore_ascii_case(check) {
            return i as usize;
        }
        i += 1;
    }
    0
}

/// `M_CheckParm`.
pub fn check_parm(argv: &[String], check: &str) -> usize {
    check_parm_with_args(argv, check, 0)
}

/// `M_ParmExists`.
pub fn parm_exists(argv: &[String], check: &str) -> bool {
    check_parm(argv, check) != 0
}

/// `M_FileExists`: the C version stats the path; a plain file test matches.
pub fn file_exists(path: &str) -> bool {
    Path::new(path).is_file()
}