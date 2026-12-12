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
        "math" if args.len() == 4 => math_mode(&args[2], &args[3]),
        "wad" if args.len() == 4 => wad_mode(&args[2], &args[3]),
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

/// `strtoll(t, NULL, 0)`: optional sign, `0x` hex, leading-0 octal, else decimal;
/// stops at the first bad character and clamps on overflow.
fn strtoll(t: &str) -> i64 {
    let b = t.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']).as_bytes();
    let (neg, mut i) = match b.first() {
        Some(b'-') => (true, 1),
        Some(b'+') => (false, 1),
        _ => (false, 0),
    };
    let mut base = 10u32;
    if b.get(i) == Some(&b'0') {
        if matches!(b.get(i + 1), Some(b'x' | b'X')) && b.get(i + 2).is_some_and(|c| c.is_ascii_hexdigit()) {
            base = 16;
            i += 2;
        } else {
            base = 8;
        }
    }
    let mut v: i128 = 0;
    while let Some(d) = b.get(i).and_then(|&c| (c as char).to_digit(base)) {
        v = (v * base as i128 + d as i128).min(1 << 70);
        i += 1;
    }
    let v = if neg { -v } else { v };
    v.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

fn math_mode(case: &str, out: &str) -> ExitCode {
    use doom::m_fixed::{fixed_div, fixed_mul};
    use doom::tables::{FINESINE, FINETANGENT, TANTOANGLE};
    use doom::tables_math::{SLOPERANGE, aprox_distance, point_to_angle2, slope_div};
    use std::fmt::Write;

    let text = match std::fs::read(case) {
        Ok(t) => String::from_utf8_lossy(&t).into_owned(),
        Err(e) => {
            eprintln!("doom-headless: cannot open case {case}: {e}");
            return ExitCode::from(1);
        }
    };
    let mut rng = doom::m_random::Random::new();
    let mut o = String::new();
    for line in text.split('\n') {
        let line = line.trim_end_matches('\r');
        let mut toks = line.split(' ').filter(|t| !t.is_empty());
        let Some(op) = toks.next() else { continue };
        if op.starts_with('#') || op == "mode" {
            continue;
        }
        let a: Vec<i64> = toks.take(4).map(strtoll).collect();
        let n = a.len();
        o.push_str(op);
        for v in &a {
            let _ = write!(o, " {v}");
        }
        o.push_str(" =");
        let r = match (op, n) {
            ("FixedMul", 2) => Some(fixed_mul(a[0] as i32, a[1] as i32).to_string()),
            ("FixedDiv", 2) => Some(fixed_div(a[0] as i32, a[1] as i32).to_string()),
            ("finesine", 1) if (0..FINESINE.len() as i64).contains(&a[0]) => Some(FINESINE[a[0] as usize].to_string()),
            ("finetangent", 1) if (0..FINETANGENT.len() as i64).contains(&a[0]) => {
                Some(FINETANGENT[a[0] as usize].to_string())
            }
            ("tantoangle", 1) if (0..=SLOPERANGE as i64).contains(&a[0]) => Some(TANTOANGLE[a[0] as usize].to_string()),
            ("SlopeDiv", 2) => Some((slope_div(a[0] as u32, a[1] as u32) as i32).to_string()),
            ("PointToAngle2", 4) => {
                Some(point_to_angle2(a[0] as i32, a[1] as i32, a[2] as i32, a[3] as i32).to_string())
            }
            ("AproxDistance", 2) => Some(aprox_distance(a[0] as i32, a[1] as i32).to_string()),
            ("M_Random" | "P_Random", 1) => {
                rng.clear();
                for _ in 0..a[0] {
                    let v = if op == "M_Random" { rng.m_random() } else { rng.p_random() };
                    let _ = write!(o, " {v}");
                }
                Some(String::new())
            }
            _ => None,
        };
        match r {
            Some(s) if !s.is_empty() => {
                o.push(' ');
                o.push_str(&s);
            }
            Some(_) => {}
            None => o.push_str(" ?"),
        }
        o.push('\n');
    }
    if let Err(e) = std::fs::write(out, o) {
        eprintln!("doom-headless: cannot write {out}: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// `iwad_path` in the harness: names are file names in `$DOOM_IWAD_DIR`.
fn iwad_path(name: &str) -> Option<String> {
    if name.contains('/') || name == ".." || name == "." {
        return None;
    }
    let dir = std::env::var("DOOM_IWAD_DIR").ok().filter(|d| !d.is_empty());
    Some(format!("{}/{name}", dir.as_deref().unwrap_or("/opt/freedoom")))
}

/// `atoi`.
fn atoi(t: &[u8]) -> i32 {
    let mut i = 0;
    while i < t.len() && matches!(t[i], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        i += 1;
    }
    let neg = i < t.len() && t[i] == b'-';
    if i < t.len() && (t[i] == b'-' || t[i] == b'+') {
        i += 1;
    }
    let mut v: i64 = 0;
    while i < t.len() && t[i].is_ascii_digit() {
        v = (v * 10 + (t[i] - b'0') as i64).min(1 << 40);
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}

fn wad_mode(case: &str, out: &str) -> ExitCode {
    use std::io::Write;

    let die = |what: &str| {
        eprintln!("doom-headless: {what}");
        ExitCode::from(1)
    };
    let text = match std::fs::read(case) {
        Ok(t) => t,
        Err(e) => return die(&format!("cannot open case {case}: {e}")),
    };
    let mut wads = doom::w_wad::Wads::new();
    let mut o: Vec<u8> = Vec::new();
    for line in text.split(|&c| c == b'\n') {
        let mut line = line;
        while let [rest @ .., b'\r'] = line {
            line = rest;
        }
        let mut toks = line.split(|&c| c == b' ').filter(|t| !t.is_empty());
        let Some(tok) = toks.next() else { continue };
        if tok[0] == b'#' || tok == b"mode" {
            continue;
        }
        match tok {
            b"iwad" => {
                let Some(name) = toks.next() else { return die("iwad needs a name") };
                let name = String::from_utf8_lossy(name);
                let Some(path) = iwad_path(&name) else { return die("bad iwad name") };
                if let Err(e) = wads.add_file(&path) {
                    return die(&format!("cannot load {name}: {e}"));
                }
                let _ = writeln!(o, "N {}", wads.num_lumps());
            }
            b"lump" | b"index" => {
                let Some(arg) = toks.next() else { return die("lump/index needs an argument") };
                let num;
                if tok == b"lump" {
                    num = wads.check_num_for_name(arg);
                    o.extend_from_slice(b"L ");
                    o.extend(arg.iter().take_while(|&&c| c != 0));
                    let _ = write!(o, " {num}");
                } else {
                    num = atoi(arg);
                    if num < 0 || num as usize >= wads.num_lumps() {
                        let _ = writeln!(o, "I {num} -1");
                        continue;
                    }
                    let _ = write!(o, "I {num} ");
                    o.extend_from_slice(wads.lumps[num as usize].name_bytes());
                }
                if num >= 0 {
                    let len = wads.lump_length(num as usize);
                    let data = match wads.read_lump(num as usize) {
                        Ok(d) => d,
                        Err(e) => return die(&e.to_string()),
                    };
                    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
                    for &b in data {
                        h ^= b as u64;
                        h = h.wrapping_mul(0x100_0000_01b3);
                    }
                    let _ = write!(o, " {len} {h:016x}");
                }
                o.push(b'\n');
            }
            _ => return die(&format!("unknown wad line {}", String::from_utf8_lossy(tok))),
        }
    }
    if let Err(e) = std::fs::write(out, o) {
        return die(&format!("cannot write {out}: {e}"));
    }
    ExitCode::SUCCESS
}
