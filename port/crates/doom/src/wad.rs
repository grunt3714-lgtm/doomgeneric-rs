//! WAD loading and lump lookup: w_wad.c and w_file_stdc.c of doomgeneric.
//!
//! A WAD file is read into memory once; `W_Read` of the original (an
//! `fseek` plus `fread`) becomes a copy out of that buffer that stops at the
//! end of the file. Errors the original reports with `I_Error` come back as
//! `Err(message)`.
//!
//! The name hash table of w_wad.c is left unbuilt (as in the headless test
//! harness, which only ever calls `W_AddFile`), so `W_CheckNumForName`
//! uses the linear backward scan: the LAST matching lump wins.

use std::fmt;
use std::path::Path;

/// An `I_Error` of the original: the message it would print.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WadError(pub String);

impl fmt::Display for WadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One opened file (`wad_file_t`).
#[derive(Debug)]
struct WadFile {
    data: Vec<u8>,
}

impl WadFile {
    /// `W_StdC_Read`: copies up to `buf.len()` bytes from `offset`, returns
    /// how many were copied (short at the end of the file).
    fn read(&self, offset: u32, buf: &mut [u8]) -> usize {
        let start = offset as usize;
        if start >= self.data.len() {
            return 0;
        }
        let n = buf.len().min(self.data.len() - start);
        buf[..n].copy_from_slice(&self.data[start..start + n]);
        n
    }
}

/// `lumpinfo_t`.
#[derive(Clone, Debug)]
pub struct LumpInfo {
    /// The name as stored: 8 bytes, not necessarily NUL-terminated.
    pub name: [u8; 8],
    file: usize,
    pub position: i32,
    pub size: i32,
}

impl LumpInfo {
    /// The name up to its first NUL (what `%s` of a copy prints, and what
    /// `%.8s` prints of the stored 8 bytes).
    pub fn name_str(&self) -> &[u8] {
        let end = self.name.iter().position(|&c| c == 0).unwrap_or(8);
        &self.name[..end]
    }
}

/// The lump directory of every file added (`lumpinfo`, `numlumps` of
/// w_wad.c).
#[derive(Debug, Default)]
pub struct Wad {
    files: Vec<WadFile>,
    pub lumps: Vec<LumpInfo>,
}

/// `strncasecmp(a, b, 8) == 0`, where a missing byte counts as NUL.
fn names_equal(a: &[u8], b: &[u8]) -> bool {
    for i in 0..8 {
        let ca = a.get(i).copied().unwrap_or(0);
        let cb = b.get(i).copied().unwrap_or(0);
        if ca.to_ascii_lowercase() != cb.to_ascii_lowercase() {
            return false;
        }
        if ca == 0 {
            return true;
        }
    }
    true
}

fn read_i32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Wad {
    pub fn new() -> Self {
        Self::default()
    }

    /// `numlumps`.
    pub fn num_lumps(&self) -> u32 {
        self.lumps.len() as u32
    }

    /// `W_AddFile`. `Ok(false)` when the file cannot be opened (the
    /// original returns NULL), `Err` for its `I_Error`s.
    pub fn add_file(&mut self, path: &Path) -> Result<bool, WadError> {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => return Ok(false),
        };
        let file = WadFile { data };
        let pb = path.as_os_str().as_encoded_bytes();
        let is_wad = pb.len() >= 3 && pb[pb.len() - 3..].eq_ignore_ascii_case(b"wad");

        // The directory as it is on disk: 16 bytes per lump.
        let mut fileinfo: Vec<u8>;
        let count: usize;
        if !is_wad {
            // Single-lump file: a fake WAD directory with the file's base
            // name (without extension) as the lump name.
            fileinfo = vec![0u8; 16];
            fileinfo[4..8].copy_from_slice(&(file.data.len() as i32).to_le_bytes());
            fileinfo[8..16].copy_from_slice(&extract_file_base(pb));
            count = 1;
        } else {
            let mut header = [0u8; 12];
            file.read(0, &mut header);
            if &header[0..4] != b"IWAD" && &header[0..4] != b"PWAD" {
                return Err(WadError(format!(
                    "Wad file {} doesn't have IWAD or PWAD id\n",
                    path.display()
                )));
            }
            let numlumps = read_i32(&header, 4);
            let infotableofs = read_i32(&header, 8);
            if numlumps < 0 {
                return Err(WadError(format!(
                    "Z_Malloc: failed on allocation of {} bytes",
                    numlumps.wrapping_mul(16)
                )));
            }
            count = numlumps as usize;
            fileinfo = vec![0u8; count * 16];
            file.read(infotableofs as u32, &mut fileinfo);
        }

        let fidx = self.files.len();
        self.files.push(file);
        for i in 0..count {
            let e = &fileinfo[i * 16..i * 16 + 16];
            // strncpy: copy up to the first NUL, pad the rest with NULs.
            let mut name = [0u8; 8];
            for (k, &c) in e[8..16].iter().enumerate() {
                if c == 0 {
                    break;
                }
                name[k] = c;
            }
            self.lumps.push(LumpInfo {
                name,
                file: fidx,
                position: read_i32(e, 0),
                size: read_i32(e, 4),
            });
        }
        Ok(true)
    }

    /// `W_CheckNumForName`: the lump's number, or -1. The LAST match wins.
    pub fn check_num_for_name(&self, name: &[u8]) -> i32 {
        for i in (0..self.lumps.len()).rev() {
            if names_equal(&self.lumps[i].name, name) {
                return i as i32;
            }
        }
        -1
    }

    /// `W_LumpLength`.
    pub fn lump_length(&self, lump: u32) -> Result<i32, WadError> {
        if lump >= self.num_lumps() {
            return Err(WadError(format!("W_LumpLength: {} >= numlumps", lump as i32)));
        }
        Ok(self.lumps[lump as usize].size)
    }

    /// `W_ReadLump`: the lump's bytes.
    pub fn read_lump(&self, lump: usize) -> Result<Vec<u8>, WadError> {
        let l = &self.lumps[lump];
        if l.size < 0 {
            return Err(WadError(format!(
                "Z_Malloc: failed on allocation of {} bytes",
                l.size
            )));
        }
        let mut buf = vec![0u8; l.size as usize];
        let c = self.files[l.file].read(l.position as u32, &mut buf);
        if (c as i32) < l.size {
            return Err(WadError(format!(
                "W_ReadLump: only read {} of {} on lump {}",
                c,
                l.size,
                lump
            )));
        }
        Ok(buf)
    }
}

/// `M_ExtractFileBase`: the file name without directory and extension,
/// upper-cased, at most 8 characters.
fn extract_file_base(path: &[u8]) -> [u8; 8] {
    let start = path
        .iter()
        .rposition(|&c| c == b'/' || c == b'\\')
        .map_or(0, |p| p + 1);
    let mut dest = [0u8; 8];
    let mut n = 0;
    for &c in &path[start..] {
        if c == b'.' || c == 0 {
            break;
        }
        if n >= 8 {
            break;
        }
        dest[n] = c.to_ascii_uppercase();
        n += 1;
    }
    dest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(names_equal(b"PLAYPAL\0", b"playpal"));
        assert!(names_equal(b"ABCDEFGH", b"ABCDEFGHXYZ"));
        assert!(!names_equal(b"PLAYPAL\0", b"PLAYPA"));
    }

    #[test]
    fn last_lump_wins() {
        let mut w = Wad::new();
        for (k, nm) in
            [b"AAA\0\0\0\0\0", b"BBB\0\0\0\0\0", b"AAA\0\0\0\0\0"].iter().enumerate()
        {
            w.lumps.push(LumpInfo {
                name: **nm,
                file: 0,
                position: k as i32,
                size: 0,
            });
        }
        assert_eq!(w.check_num_for_name(b"AAA"), 2);
        assert_eq!(w.check_num_for_name(b"aaa"), 2);
        assert_eq!(w.check_num_for_name(b"BBB"), 1);
        assert_eq!(w.check_num_for_name(b"CCC"), -1);
    }
}