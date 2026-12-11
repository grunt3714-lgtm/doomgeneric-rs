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
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    debug_assert_eq!(doom::RESX * doom::RESY, 256_000);
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "wad" => {
            if args.len() != 4 {
                usage();
                return ExitCode::from(2);
            }
            wad_mode(&args[2], &args[3])
        }
        "run" | "math" => {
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

/// The wad mode of the harness (`wad_mode` in ref/harness/harness.c).
///
/// Everything is byte-oriented: case files and traces carry raw bytes
/// (the reference reads them as latin-1), and lump names are arbitrary
/// 8-byte strings, so no UTF-8 validation happens anywhere here.
fn wad_mode(case_path: &str, out_path: &str) -> ExitCode {
    let dir = std::env::var_os("DOOM_IWAD_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/opt/freedoom"));
    wad_mode_in(case_path, out_path, &dir)
}

fn wad_mode_in(case_path: &str, out_path: &str, iwad_dir: &Path) -> ExitCode {
    let case = match std::fs::read(case_path) {
        Ok(b) => b,
        Err(_) => return die("cannot open case", case_path),
    };
    let mut out = match std::fs::File::create(out_path) {
        Ok(f) => f,
        Err(_) => return die("cannot write", out_path),
    };

    let mut wads = doom::wad::Wads::new();
    for raw in split_lines(&case) {
        // strtok(line, " "): split on single spaces, empty tokens skipped.
        let mut toks = raw.split(|c| *c == b' ').filter(|t| !t.is_empty());
        let tok = match toks.next() {
            None => continue,
            Some(t) => t,
        };
        if tok[0] == b'#' || tok == b"mode" {
            continue;
        }
        if tok == b"iwad" {
            let name = match toks.next() {
                Some(n) => n,
                None => return die("iwad needs a name", ""),
            };
            let path = match iwad_path(name, iwad_dir) {
                Ok(p) => p,
                Err(_) => return die("bad iwad name", &String::from_utf8_lossy(name)),
            };
            if wads.add_file(&path).is_err() {
                return die("cannot load", &String::from_utf8_lossy(name));
            }
            // "N %u": the total number of lumps after W_AddFile.
            if out.write_all(format!("N {}\n", wads.num_lumps()).as_bytes()).is_err() {
                return die("cannot write", out_path);
            }
        } else if tok == b"lump" || tok == b"index" {
            let arg = match toks.next() {
                Some(a) => a,
                None => return die("lump/index needs an argument", ""),
            };
            let mut line = Vec::new();
            if tok == b"lump" {
                // "L <name> <num>" + " <len> <hash>" when found.
                let num = wads.check_num_for_name(arg);
                line.extend_from_slice(b"L ");
                line.extend_from_slice(arg);
                let _ = write!(line, " {num}");
                if num >= 0 {
                    match lump_fields(&wads, num as usize) {
                        Ok(s) => line.extend_from_slice(s.as_bytes()),
                        Err(_) => return die("cannot read lump", ""),
                    }
                }
            } else {
                // "I <num> -1" out of range, else "I <num> <name>" + hash.
                let num = atoi(arg);
                if num < 0 || num as u32 >= wads.num_lumps() {
                    let _ = write!(line, "I {num} -1");
                    line.push(b'\n');
                    if out.write_all(&line).is_err() {
                        return die("cannot write", out_path);
                    }
                    continue;
                }
                let _ = write!(line, "I {num} ");
                // "%.8s": up to 8 bytes, stopping at the first NUL.
                let name = wads.lump_name(num as usize).unwrap_or([0; 8]);
                let end = name.iter().position(|b| *b == 0).unwrap_or(8);
                line.extend_from_slice(&name[..end]);
                match lump_fields(&wads, num as usize) {
                    Ok(s) => line.extend_from_slice(s.as_bytes()),
                    Err(_) => return die("cannot read lump", ""),
                }
            }
            line.push(b'\n');
            if out.write_all(&line).is_err() {
                return die("cannot write", out_path);
            }
        } else {
            return die("unknown wad line", &String::from_utf8_lossy(tok));
        }
    }
    if out.flush().is_err() {
        return die("cannot write", out_path);
    }
    ExitCode::from(0)
}

/// " <len> <hash>" as " %d %016llx" in the harness: W_LumpLength,
/// W_ReadLump and fnv_bytes over the lump data.
fn lump_fields(wads: &doom::wad::Wads, num: usize) -> Result<String, ()> {
    let len = wads.lump_length(num).ok_or(())?;
    let data = wads.lump_data(num).ok_or(())?;
    let hash = doom::wad::fnv1a(data);
    Ok(format!(" {len} {hash:016x}"))
}

/// `iwad_path` of the harness: `<dir>/<name>` (dir is $DOOM_IWAD_DIR or
/// /opt/freedoom), rejecting names with a '/', ".." or ".". IWAD names in
/// case files are file names; the checks only generate ASCII ones, so the
/// lossy conversion below is exact for everything the harness produces.
fn iwad_path(name: &[u8], dir: &Path) -> Result<PathBuf, ()> {
    if name.contains(&b'/') || name == b".." || name == b"." {
        return Err(());
    }
    let name = String::from_utf8_lossy(name);
    Ok(dir.join(name.as_ref()))
}

/// Split into lines the way the harness's read_line does: on '\n', with
/// trailing '\n' and '\r' bytes stripped.
fn split_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split(|c| *c == b'\n').map(|l| {
        let mut end = l.len();
        while end > 0 && (l[end - 1] == b'\n' || l[end - 1] == b'\r') {
            end -= 1;
        }
        &l[..end]
    })
}

/// C `atoi`: optional sign, then digits; stops at the first non-digit.
fn atoi(s: &[u8]) -> i32 {
    let mut i = 0;
    while i < s.len() && s[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let mut acc: i64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        acc = acc * 10 + i64::from(s[i] - b'0');
        i += 1;
    }
    if neg {
        (-acc) as i32
    } else {
        acc as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal PWAD in memory: header, lump data, directory.
    fn make_wad(lumps: &[(&[u8], &[u8; 8])]) -> Vec<u8> {
        let mut data: Vec<u8> = Vec::new();
        let mut entries: Vec<(i32, i32, [u8; 8])> = Vec::new();
        for (payload, name) in lumps {
            // Positions are from the start of the file, as in a real WAD.
            let pos = (12 + data.len()) as i32;
            data.extend_from_slice(payload);
            entries.push((pos, payload.len() as i32, **name));
        }
        let info_ofs = 12 + data.len();
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"PWAD");
        out.extend_from_slice(&(entries.len() as i32).to_le_bytes());
        out.extend_from_slice(&(info_ofs as i32).to_le_bytes());
        out.extend_from_slice(&data);
        for (pos, size, name) in entries {
            out.extend_from_slice(&pos.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&name);
        }
        out
    }

    fn run_case(lines: &[&[u8]]) -> (ExitCode, Vec<u8>) {
        let dir = std::env::temp_dir();
        let case = dir.join("doom-headless-wad-test.case");
        let out = dir.join("doom-headless-wad-test.out");
        let mut buf = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                buf.push(b'\n');
            }
            buf.extend_from_slice(l);
        }
        std::fs::write(&case, &buf).unwrap();
        let code = wad_mode_in(case.to_str().unwrap(), out.to_str().unwrap(), Path::new("/nonexistent"));
        let bytes = std::fs::read(&out).unwrap_or_default();
        std::fs::remove_file(&case).ok();
        std::fs::remove_file(&out).ok();
        (code, bytes)
    }

    #[test]
    fn atoi_matches_c() {
        assert_eq!(atoi(b"17"), 17);
        assert_eq!(atoi(b"-3"), -3);
        assert_eq!(atoi(b"+5"), 5);
        assert_eq!(atoi(b"12abc"), 12);
        assert_eq!(atoi(b"abc"), 0);
        assert_eq!(atoi(b""), 0);
        assert_eq!(atoi(b" 42"), 42);
        assert_eq!(atoi(b"-0"), 0);
    }

    #[test]
    fn lines_and_tokens() {
        let case = b"mode wad\r\n# comment\niwad freedoom1.wad\n\nlump  PLAYPAL\n";
        let lines: Vec<_> = split_lines(case).collect();
        assert_eq!(lines[0], b"mode wad");
        assert_eq!(lines[1], b"# comment");
        assert_eq!(lines[2], b"iwad freedoom1.wad");
        assert_eq!(lines[3], b"");
        // Double space: strtok skips the empty token.
        let toks: Vec<_> = lines[4]
            .split(|c| *c == b' ')
            .filter(|t| !t.is_empty())
            .collect();
        assert_eq!(toks, vec![&b"lump"[..], &b"PLAYPAL"[..]]);
    }

    #[test]
    fn wad_mode_end_to_end_on_a_synthetic_wad() {
        let dir = std::env::temp_dir().join("doom-headless-wad-e2e");
        std::fs::create_dir_all(&dir).unwrap();
        // Two lumps: "FIRST" holds AAA, "SECOND" holds BBBBB.
        let wad = make_wad(&[
            (b"AAA", b"FIRST\0\0\0"),
            (b"BBBBB", b"SECOND\0\0"),
        ]);
        let wad_path = dir.join("synthetic.wad");
        std::fs::write(&wad_path, &wad).unwrap();

        let case = dir.join("e2e.case");
        let out = dir.join("e2e.out");
        let lines = [
            b"mode wad".as_slice(),
            b"iwad synthetic.wad",
            b"lump first",
            b"lump SECOND",
            b"lump NOSUCH",
            b"index 0",
            b"index 1",
            b"index -1",
            b"index 2",
        ];
        let mut buf = Vec::new();
        for l in &lines {
            buf.extend_from_slice(l);
            buf.push(b'\n');
        }
        std::fs::write(&case, &buf).unwrap();
        let code = wad_mode_in(case.to_str().unwrap(), out.to_str().unwrap(), &dir);
        assert_eq!(code, ExitCode::from(0));
        let text = String::from_utf8(std::fs::read(&out).unwrap()).unwrap();
        let expected = {
            let h_first = doom::wad::fnv1a(b"AAA");
            let h_second = doom::wad::fnv1a(b"BBBBB");
            format!(
                "N 2\n\
                 L first 0 3 {h_first:016x}\n\
                 L SECOND 1 5 {h_second:016x}\n\
                 L NOSUCH -1\n\
                 I 0 FIRST 3 {h_first:016x}\n\
                 I 1 SECOND 5 {h_second:016x}\n\
                 I -1 -1\n\
                 I 2 -1\n"
            )
        };
        assert_eq!(text, expected);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bad_lines_die() {
        // Unknown line: exit 2.
        let (code, _) = run_case(&[b"mode wad", b"bogus x"]);
        assert_eq!(code, ExitCode::from(2));
        // Unknown iwad name: exit 2.
        let (code, _) = run_case(&[b"iwad ../evil.wad"]);
        assert_eq!(code, ExitCode::from(2));
        // Missing argument: exit 2.
        let (code, _) = run_case(&[b"lump"]);
        assert_eq!(code, ExitCode::from(2));
    }
}