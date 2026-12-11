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

mod run;

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

pub(crate) const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
pub(crate) const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The harness's `fnv_bytes`: FNV-1a over raw bytes.
pub(crate) fn fnv_bytes(data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    for &b in data {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// The harness's `die`: a message on stderr and exit code 2.
pub(crate) fn die(msg: &str) -> ! {
    eprintln!("doom-headless: {msg}");
    std::process::exit(2);
}

/// The next token of a line, strtok-style with " " as the only delimiter:
/// runs of spaces are skipped, tokens are runs of non-space bytes.
pub(crate) struct Tokens<'a> {
    line: &'a [u8],
    pos: usize,
}

impl<'a> Tokens<'a> {
    pub(crate) fn next(&mut self) -> Option<&'a [u8]> {
        while self.pos < self.line.len() && self.line[self.pos] == b' ' {
            self.pos += 1;
        }
        if self.pos >= self.line.len() {
            return None;
        }
        let start = self.pos;
        while self.pos < self.line.len() && self.line[self.pos] != b' ' {
            self.pos += 1;
        }
        Some(&self.line[start..self.pos])
    }
}

/// The C `strtoll` (base 0): optional sign, decimal / octal / hex digits,
/// saturating on overflow, trailing junk ignored.
pub(crate) fn strtoll(t: &[u8]) -> i64 {
    let mut i = 0;
    while i < t.len()
        && matches!(t[i], b'\t' | b'\n' | 0x0b | b'\x0c' | b'\r' | b' ')
    {
        i += 1;
    }
    let mut neg = false;
    if i < t.len() && (t[i] == b'+' || t[i] == b'-') {
        neg = t[i] == b'-';
        i += 1;
    }
    let mut radix: u32 = 10;
    if i < t.len() && t[i] == b'0' {
        if i + 1 < t.len() && (t[i + 1] | 0x20) == b'x' {
            radix = 16;
            i += 2;
        } else {
            radix = 8;
        }
    }
    // The magnitude limit of the result type (LLONG_MAX, or LLONG_MIN's
    // magnitude which is one more).
    let limit: u64 = if neg { 1u64 << 63 } else { (1u64 << 63) - 1 };
    let mut acc: u64 = 0;
    let mut overflow = false;
    while i < t.len() {
        let Some(d) = (t[i] as char).to_digit(radix) else { break };
        i += 1;
        if d as u64 > limit || acc > limit / u64::from(radix)
            || (acc == limit / u64::from(radix) && d as u64 > limit % u64::from(radix))
        {
            // Saturate, but keep consuming digits.
            overflow = true;
        } else {
            acc = acc * u64::from(radix) + u64::from(d);
        }
    }
    if overflow {
        return if neg { i64::MIN } else { i64::MAX };
    }
    if neg {
        if acc <= i64::MAX as u64 {
            -(acc as i64)
        } else {
            i64::MIN
        }
    } else {
        acc as i64
    }
}

/// The C `atoi`, for index values (the harness relies on ints).
pub(crate) fn atoi(t: &[u8]) -> i32 {
    strtoll(t) as i32
}

/// The bytes of a case file after `read_line`: lines without the trailing
/// newline / carriage return.
pub(crate) fn read_lines(path: &str) -> Vec<Vec<u8>> {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => die("cannot open case"),
    };
    let mut lines = Vec::new();
    let mut cur = Vec::new();
    for &b in &data {
        if b == b'\n' {
            if cur.last() == Some(&b'\r') {
                cur.pop();
            }
            lines.push(std::mem::take(&mut cur));
        } else {
            cur.push(b);
        }
    }
    // A final line without a newline still counts (fgets returns it).
    if !cur.is_empty() {
        if cur.last() == Some(&b'\r') {
            cur.pop();
        }
        lines.push(cur);
    }
    lines
}

/// The `iwad_path` of the harness: `$DOOM_IWAD_DIR` (default /opt/freedoom)
/// joined with the name; names with a slash, "." or ".." are rejected.
pub(crate) fn iwad_path(name: &[u8]) -> PathBuf {
    if name.contains(&b'/') || name == b".." || name == b"." {
        die("bad iwad name");
    }
    let name = String::from_utf8_lossy(name).into_owned();
    let dir = match std::env::var("DOOM_IWAD_DIR") {
        Ok(d) if !d.is_empty() => d,
        _ => "/opt/freedoom".to_string(),
    };
    PathBuf::from(dir).join(name)
}

fn wad_mode(case_path: &str, out: &str) -> ExitCode {
    let lines = read_lines(case_path);
    let out = match File::create(out) {
        Ok(f) => f,
        Err(_) => die("cannot write"),
    };
    let mut out = BufWriter::new(out);

    let mut wad = doom::wad::Wad::new();
    for line in &lines {
        let mut t = Tokens { line, pos: 0 };
        let Some(tok) = t.next() else { continue };
        if tok.first() == Some(&b'#') || tok == b"mode" {
            continue;
        }
        if tok == b"iwad" {
            let Some(name) = t.next() else {
                die("iwad needs a name");
            };
            match wad.add_file(&iwad_path(name)) {
                Ok(true) => {}
                Ok(false) | Err(_) => die("cannot load"),
            }
            let _ = writeln!(out, "N {}", wad.num_lumps());
        } else if tok == b"lump" || tok == b"index" {
            let Some(arg) = t.next() else {
                die("lump/index needs an argument");
            };
            let mut line: Vec<u8> = Vec::new();
            let num;
            if tok == b"lump" {
                num = wad.check_num_for_name(arg);
                line.extend_from_slice(b"L ");
                line.extend_from_slice(arg);
                let _ = write!(line, " {num}");
            } else {
                num = atoi(arg);
                if num < 0 || num as u32 >= wad.num_lumps() {
                    let _ = writeln!(out, "I {num} -1");
                    continue;
                }
                line.extend_from_slice(format!("I {num} ").as_bytes());
                line.extend_from_slice(wad.lumps[num as usize].name_str());
            }
            if num >= 0 {
                let len = match wad.lump_length(num as u32) {
                    Ok(l) => l,
                    Err(_) => die("cannot load"),
                };
                let data = match wad.read_lump(num as usize) {
                    Ok(d) => d,
                    Err(_) => die("cannot load"),
                };
                let _ = write!(line, " {len} {:016x}", fnv_bytes(&data));
            }
            line.push(b'\n');
            let _ = out.write_all(&line);
        } else {
            die("unknown wad line");
        }
    }
    let _ = out.flush();
    ExitCode::SUCCESS
}

fn math_mode(case_path: &str, out: &str) -> ExitCode {
    let lines = read_lines(case_path);
    let out = match File::create(out) {
        Ok(f) => f,
        Err(_) => die("cannot write"),
    };
    let mut out = BufWriter::new(out);

    let mut rnd = doom::random::Random::new();
    for line in &lines {
        let mut t = Tokens { line, pos: 0 };
        let Some(op) = t.next() else { continue };
        if op.first() == Some(&b'#') || op == b"mode" {
            continue;
        }
        let mut a = [0i64; 4];
        let mut n = 0;
        while n < 4 {
            let Some(tok) = t.next() else { break };
            a[n] = strtoll(tok);
            n += 1;
        }

        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(op);
        for i in 0..n {
            let _ = write!(buf, " {}", a[i]);
        }
        buf.extend_from_slice(b" =");

        let f = |x: i64| x as i32; // the C casts long long to fixed_t (int)
        if tok_op(op, "FixedMul") && n == 2 {
            let _ = write!(buf, " {}", doom::fixed::fixed_mul(f(a[0]), f(a[1])));
        } else if tok_op(op, "FixedDiv") && n == 2 {
            let _ = write!(buf, " {}", doom::fixed::fixed_div(f(a[0]), f(a[1])));
        } else if tok_op(op, "finesine") && n == 1 && a[0] >= 0 && a[0] < 5 * 8192 / 4 {
            let _ = write!(buf, " {}", doom::tables::FINESINE[a[0] as usize]);
        } else if tok_op(op, "finetangent") && n == 1 && a[0] >= 0 && a[0] < 8192 / 2 {
            let _ = write!(buf, " {}", doom::tables::FINETANGENT[a[0] as usize]);
        } else if tok_op(op, "tantoangle") && n == 1 && a[0] >= 0 && a[0] <= 2048 {
            let _ = write!(buf, " {}", doom::tables::TANTOANGLE[a[0] as usize]);
        } else if tok_op(op, "SlopeDiv") && n == 2 {
            let _ = write!(buf, " {}", doom::tables::slope_div(a[0] as u32, a[1] as u32));
        } else if tok_op(op, "PointToAngle2") && n == 4 {
            let ang = doom::angle::point_to_angle2(f(a[0]), f(a[1]), f(a[2]), f(a[3]));
            let _ = write!(buf, " {ang}");
        } else if tok_op(op, "AproxDistance") && n == 2 {
            let _ = write!(buf, " {}", doom::angle::aprox_distance(f(a[0]), f(a[1])));
        } else if (tok_op(op, "M_Random") || tok_op(op, "P_Random")) && n == 1 {
            rnd.clear();
            let m = op[0] == b'M';
            let mut i = 0;
            while i < a[0] {
                let v = if m { rnd.m_random() } else { rnd.p_random() };
                let _ = write!(buf, " {v}");
                i += 1;
            }
        } else {
            buf.extend_from_slice(b" ?");
        }
        buf.push(b'\n');
        let _ = out.write_all(&buf);
    }
    let _ = out.flush();
    ExitCode::SUCCESS
}

fn tok_op(a: &[u8], b: &str) -> bool {
    a == b.as_bytes()
}

fn main() -> ExitCode {
    debug_assert_eq!(doom::RESX * doom::RESY, 256_000);
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 4 && args[1] == "wad" {
        return wad_mode(&args[2], &args[3]);
    }
    if args.len() == 4 && args[1] == "math" {
        return math_mode(&args[2], &args[3]);
    }
    match args.get(1).map(String::as_str).unwrap_or("") {
        "run" => {
            if args.len() != 5 {
                eprintln!("usage: doom-headless run CASE OUT WORKDIR");
                return ExitCode::from(2);
            }
            run::run_mode(&args[2], &args[3], &args[4])
        }
        _ => {
            eprintln!(
                "usage: doom-headless run CASE OUT WORKDIR | wad CASE OUT | math CASE OUT"
            );
            ExitCode::from(2)
        }
    }
}