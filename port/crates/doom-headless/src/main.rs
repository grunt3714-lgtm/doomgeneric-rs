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

use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    debug_assert_eq!(doom::RESX * doom::RESY, 256_000);
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "math" => {
            if args.len() != 4 {
                usage();
                return ExitCode::from(2);
            }
            math_mode(&args[2], &args[3])
        }
        "run" | "wad" => {
            eprintln!("doom-headless: mode {mode} is not implemented yet");
            ExitCode::from(3)
        }
        _ => {
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!("usage: doom-headless run CASE OUT WORKDIR | wad CASE OUT | math CASE OUT");
}

/// `die` of the harness: a message on stderr and exit code 2. The trace
/// written so far stays on disk, as it does there (exit() flushes).
fn die(msg: &str, arg: &str) -> ExitCode {
    eprintln!("doom-headless: {msg} {arg}");
    ExitCode::from(2)
}

/// The math mode of the harness (`math_mode` in ref/harness/harness.c).
///
/// Every line echoes the op and its parsed arguments, then the result
/// of the C function the harness calls, or " ?" when the op is unknown
/// or its arguments do not fit. Numbers are decimal; the arguments are
/// parsed with `strtoll(t, NULL, 0)` and printed back as 64-bit values,
/// while the C calls receive them truncated to `fixed_t` (32-bit).
fn math_mode(case_path: &str, out_path: &str) -> ExitCode {
    let case = match std::fs::read(case_path) {
        Ok(b) => b,
        Err(_) => return die("cannot open case", case_path),
    };
    let mut out = match std::fs::File::create(out_path) {
        Ok(f) => f,
        Err(_) => return die("cannot write", out_path),
    };

    let mut rnd = doom::m_random::Rnd::new();
    for raw in split_lines(&case) {
        // strtok(line, " "): split on single spaces, empty tokens skipped.
        let mut toks = raw.split(|c| *c == b' ').filter(|t| !t.is_empty());
        let op = match toks.next() {
            None => continue,
            Some(t) => t,
        };
        if op[0] == b'#' || op == b"mode" {
            continue;
        }
        // long long a[4] = {0,0,0,0}; up to four strtoll arguments.
        let mut a = [0i64; 4];
        let mut n = 0;
        for t in toks.by_ref() {
            if n == 4 {
                break;
            }
            a[n] = strtoll_base0(t);
            n += 1;
        }

        let mut line: Vec<u8> = Vec::new();
        line.extend_from_slice(op);
        for i in 0..n {
            let _ = write!(line, " {}", a[i]);
        }
        line.extend_from_slice(b" =");

        // The harness's op dispatch, condition for condition.
        if op == b"FixedMul" && n == 2 {
            let _ = write!(line, " {}", doom::m_fixed::fixed_mul(a[0] as i32, a[1] as i32));
        } else if op == b"FixedDiv" && n == 2 {
            let _ = write!(line, " {}", doom::m_fixed::fixed_div(a[0] as i32, a[1] as i32));
        } else if op == b"finesine" && n == 1 && a[0] >= 0 && a[0] < 10240 {
            let _ = write!(line, " {}", doom::tables::FINESINE[a[0] as usize]);
        } else if op == b"finetangent" && n == 1 && a[0] >= 0 && a[0] < 4096 {
            let _ = write!(line, " {}", doom::tables::FINETANGENT[a[0] as usize]);
        } else if op == b"tantoangle" && n == 1 && a[0] >= 0 && a[0] <= 2048 {
            let _ = write!(line, " {}", doom::tables::TANTOANGLE[a[0] as usize]);
        } else if op == b"SlopeDiv" && n == 2 {
            let _ = write!(
                line,
                " {}",
                doom::tables_slope::slope_div(a[0] as u32, a[1] as u32)
            );
        } else if op == b"PointToAngle2" && n == 4 {
            let _ = write!(
                line,
                " {}",
                doom::r_angle::point_to_angle2(
                    a[0] as i32,
                    a[1] as i32,
                    a[2] as i32,
                    a[3] as i32,
                )
            );
        } else if op == b"AproxDistance" && n == 2 {
            let _ = write!(
                line,
                " {}",
                doom::r_angle::aprox_distance(a[0] as i32, a[1] as i32)
            );
        } else if (op == b"M_Random" || op == b"P_Random") && n == 1 {
            rnd.clear();
            let mut i: i64 = 0;
            while i < a[0] {
                let v = if op[0] == b'M' { rnd.m_random() } else { rnd.p_random() };
                let _ = write!(line, " {v}");
                i += 1;
            }
        } else {
            line.extend_from_slice(b" ?");
        }
        line.push(b'\n');
        if out.write_all(&line).is_err() {
            return die("cannot write", out_path);
        }
    }
    if out.flush().is_err() {
        return die("cannot write", out_path);
    }
    ExitCode::from(0)
}

/// C `strtoll(t, NULL, 0)`: leading whitespace, optional sign, then
/// digits in base 16 (`0x`), 8 (leading `0`) or 10; stops at the first
/// character that does not fit the base; saturates at 64-bit limits.
fn strtoll_base0(t: &[u8]) -> i64 {
    let mut i = 0;
    while i < t.len() && t[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < t.len() && (t[i] == b'+' || t[i] == b'-') {
        neg = t[i] == b'-';
        i += 1;
    }
    let mut radix: u32 = 10;
    if i < t.len() && t[i] == b'0' {
        if i + 1 < t.len() && t[i + 1] | 0x20 == b'x' {
            radix = 16;
            i += 2;
        } else {
            radix = 8;
            i += 1;
        }
    }
    let cap = (i64::MAX as u128) + 1; // one past the largest magnitude
    let mut mag: u128 = 0;
    while i < t.len() {
        let d = match t[i].to_ascii_lowercase() {
            b'0'..=b'9' => u32::from(t[i] - b'0'),
            b'a'..=b'f' => u32::from(t[i] - b'a') + 10,
            _ => break,
        };
        if d >= radix {
            break;
        }
        mag = mag.saturating_mul(u128::from(radix)).saturating_add(u128::from(d));
        if mag > cap {
            mag = cap;
        }
        i += 1;
    }
    if neg {
        if mag > i64::MAX as u128 {
            i64::MIN
        } else {
            -(mag as i64)
        }
    } else if mag > i64::MAX as u128 {
        i64::MAX
    } else {
        mag as i64
    }
}

/// Split into lines the way the harness's read_line does: on '\n', with
/// trailing '\n' and '\r' bytes stripped.
fn split_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(|c| *c == b'\n')
        .map(|l| {
            let mut end = l.len();
            while end > 0 && (l[end - 1] == b'\n' || l[end - 1] == b'\r') {
                end -= 1;
            }
            &l[..end]
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strtoll_base0_matches_c() {
        assert_eq!(strtoll_base0(b"17"), 17);
        assert_eq!(strtoll_base0(b"-3"), -3);
        assert_eq!(strtoll_base0(b"+5"), 5);
        assert_eq!(strtoll_base0(b"0x10"), 16);
        assert_eq!(strtoll_base0(b"-0X1f"), -31);
        assert_eq!(strtoll_base0(b"017"), 15); // leading 0: octal
        assert_eq!(strtoll_base0(b"12abc"), 12);
        assert_eq!(strtoll_base0(b"abc"), 0);
        assert_eq!(strtoll_base0(b""), 0);
        assert_eq!(strtoll_base0(b" 42"), 42);
        assert_eq!(strtoll_base0(b"0x"), 0);
        assert_eq!(strtoll_base0(b"99999999999999999999"), i64::MAX);
        assert_eq!(strtoll_base0(b"-99999999999999999999"), i64::MIN);
        assert_eq!(strtoll_base0(b"9223372036854775807"), i64::MAX);
        assert_eq!(strtoll_base0(b"-9223372036854775808"), i64::MIN);
    }

    #[test]
    fn lines_split_like_read_line() {
        let case = b"mode math\r\n# c\nFixedMul 1 2\n";
        let lines: Vec<_> = split_lines(case).collect();
        assert_eq!(lines[0], b"mode math");
        assert_eq!(lines[1], b"# c");
        assert_eq!(lines[2], b"FixedMul 1 2");
    }

    fn run_math_case(name: &str, lines: &[&[u8]]) -> (ExitCode, String) {
        let dir = std::env::temp_dir();
        let case = dir.join(format!("doom-headless-math-{name}.case"));
        let out = dir.join(format!("doom-headless-math-{name}.out"));
        let mut buf = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                buf.push(b'\n');
            }
            buf.extend_from_slice(l);
        }
        std::fs::write(&case, &buf).unwrap();
        let code = math_mode(case.to_str().unwrap(), out.to_str().unwrap());
        let bytes = std::fs::read(&out).unwrap_or_default();
        std::fs::remove_file(&case).ok();
        std::fs::remove_file(&out).ok();
        (code, String::from_utf8(bytes).unwrap())
    }

    #[test]
    fn math_mode_trace_matches_the_harness() {
        let (code, text) = run_math_case("trace", &[
            b"mode math",
            b"FixedMul 65536 65536",
            b"FixedDiv 131072 65536",
            b"finesine 0",
            b"finetangent 0",
            b"tantoangle 1",
            b"SlopeDiv 100 512",
            b"PointToAngle2 0 0 65536 0",
            b"AproxDistance 3 4",
            b"M_Random 3",
            b"P_Random 2",
            b"bogus 1 2",
            b"FixedMul 1",
            b"finesine 10240",
            b"finesine -1",
            b"FixedMul 65536 65536 9",
        ]);
        assert_eq!(code, ExitCode::from(0));
        let expected = "\
FixedMul 65536 65536 = 65536
FixedDiv 131072 65536 = 131072
finesine 0 = 25
finetangent 0 = -170910304
tantoangle 1 = 333772
SlopeDiv 100 512 = 400
PointToAngle2 0 0 65536 0 = 0
AproxDistance 3 4 = 6
M_Random 3 = 8 109 220
P_Random 2 = 8 109
bogus 1 2 = ?
FixedMul 1 = ?
finesine 10240 = ?
finesine -1 = ?
FixedMul 65536 65536 9 = ?
";
        assert_eq!(text, expected);
    }

    #[test]
    fn math_mode_overflow_and_sign_edges() {
        // FixedDiv overflow clamps: (a^b) < 0 picks INT_MIN.
        let (code, text) = run_math_case("overflow", &[
            b"FixedDiv 1073741824 1",
            b"FixedDiv -1073741824 1",
            b"FixedDiv 1073741824 -1",
            b"FixedMul 2147483647 2147483647",
        ]);
        assert_eq!(code, ExitCode::from(0));
        let lines: Vec<&str> = text.lines().collect();
        // 1073741824 >> 14 == 65536 >= 1 -> clamp, same sign -> INT_MAX.
        assert_eq!(lines[0], "FixedDiv 1073741824 1 = 2147483647");
        // Different sign -> INT_MIN.
        assert_eq!(lines[1], "FixedDiv -1073741824 1 = -2147483648");
        assert_eq!(lines[2], "FixedDiv 1073741824 -1 = -2147483648");
        // (0x7FFFFFFF^2) >> 16 truncated to 32 bits.
        let p = (i64::from(i32::MAX)) * (i64::from(i32::MAX));
        assert_eq!(lines[3], format!("FixedMul 2147483647 2147483647 = {}", (p >> 16) as i32));
    }
}