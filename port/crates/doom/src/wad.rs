//! WAD reading: the port of doomgeneric's `w_wad.c` / `w_file.c`
//! (`W_AddFile`, `W_CheckNumForName`, `W_LumpLength`, `W_ReadLump`).
//!
//! The C reference is the specification (ref/HARNESS.md). Files are read
//! whole into memory; the stdc reader in `w_file.c` seeks and reads from
//! the open file, which is equivalent for every call the harness makes.
//!
//! Like the reference, no hash table is built here: in the harness's wad
//! mode only `W_AddFile` runs, so `W_CheckNumForName` takes the linear
//! backwards-scan path of `w_wad.c` ("scan backwards so patch lump files
//! take precedence"), which is why the last matching lump wins.
#![allow(dead_code)]

use std::path::Path;

/// FNV-1a 64-bit, as `ref/harness/harness.c` (`fnv_bytes`).
pub const FNV_OFFSET: u64 = 0xcbf29ce484222325;
pub const FNV_PRIME: u64 = 0x100000001b3;

pub fn fnv1a(data: &[u8]) -> u64 {
    let mut h = FNV_OFFSET;
    for &b in data {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// One directory entry, as `lumpinfo_t` in `w_wad.c`.
#[derive(Clone, Copy, Debug)]
pub struct LumpInfo {
    /// Offset of the lump inside its file.
    pub position: i32,
    /// Length of the lump.
    pub size: i32,
    /// The raw 8 name bytes from the directory (may hold no NUL).
    pub name: [u8; 8],
    /// Index of the file this lump lives in.
    pub file: usize,
}

/// A loaded file: its whole content, the way `w_file_stdc.c` keeps the
/// open `FILE *` (the harness never passes `-mmap`, so `mapped` stays NULL).
struct WadFile {
    bytes: Vec<u8>,
}

/// All added files plus the concatenated lump directory, the port of the
/// `lumpinfo` / `numlumps` / `lumphash` globals of `w_wad.c`. `lumphash`
/// is never built (see the module comment), so lookups scan backwards.
#[derive(Default)]
pub struct Wads {
    files: Vec<WadFile>,
    lumps: Vec<LumpInfo>,
}

impl Wads {
    pub fn new() -> Wads {
        Wads::default()
    }

    /// Total number of lumps (`numlumps`).
    pub fn num_lumps(&self) -> u32 {
        self.lumps.len() as u32
    }

    /// `W_AddFile`: open `filename` and add its lumps to the directory.
    ///
    /// Files with a `.wad` extension (case-insensitive, compared on the
    /// last three bytes as the C does) are WADs; anything else becomes one
    /// lump named after the base of the filename, as in the reference.
    pub fn add_file(&mut self, filename: &Path) -> Result<(), WadError> {
        let bytes = std::fs::read(filename).map_err(|_| WadError::Open)?;
        let length = bytes.len();
        let file = self.files.len();
        self.files.push(WadFile { bytes });

        let is_wad = filename_len_is_wad(filename);
        if !is_wad {
            // Single lump file: a fake directory entry, as `w_wad.c` does.
            let mut name = [0u8; 8];
            extract_file_base(filename, &mut name);
            self.lumps.push(LumpInfo {
                position: 0,
                size: length as i32,
                name,
                file,
            });
            return Ok(());
        }

        // WAD file: header, then the lump directory. `bytes` now lives in
        // self.files[file]; borrow it back from there.
        let fb = &self.files[file].bytes;
        if fb.len() < 12 {
            return Err(WadError::BadWad);
        }
        let ident = &fb[0..4];
        if ident != b"IWAD" && ident != b"PWAD" {
            // I_Error in the reference: not IWAD and not PWAD.
            return Err(WadError::BadWad);
        }
        let num_lumps = le_i32(&fb[4..8]);
        let info_ofs = le_i32(&fb[8..12]) as usize;
        if num_lumps < 0 {
            return Err(WadError::BadWad);
        }
        let num_lumps = num_lumps as usize;
        let dir_len = num_lumps
            .checked_mul(16)
            .ok_or(WadError::BadWad)?;
        if info_ofs.checked_add(dir_len).map_or(true, |e| e > fb.len()) {
            return Err(WadError::BadWad);
        }
        let mut entries: Vec<LumpInfo> = Vec::with_capacity(num_lumps);
        for i in 0..num_lumps {
            let e = &fb[info_ofs + 16 * i..info_ofs + 16 * i + 16];
            entries.push(LumpInfo {
                position: le_i32(&e[0..4]),
                size: le_i32(&e[4..8]),
                name: e[8..16].try_into().unwrap(),
                file,
            });
        }
        self.lumps.extend(entries);
        Ok(())
    }

    /// `W_CheckNumForName`, linear backwards-scan path: the last lump
    /// whose name matches case-insensitively (up to 8 bytes, stopping at
    /// a NUL on either side, as `strncasecmp` does) wins; -1 if none.
    pub fn check_num_for_name(&self, name: &[u8]) -> i32 {
        for i in (0..self.lumps.len()).rev() {
            if name_matches(&self.lumps[i].name, name) {
                return i as i32;
            }
        }
        -1
    }

    /// `W_LumpLength`.
    pub fn lump_length(&self, lump: usize) -> Option<i32> {
        self.lumps.get(lump).map(|l| l.size)
    }

    /// The lump's bytes, as `W_ReadLump` fills a buffer of `size`.
    pub fn lump_data(&self, lump: usize) -> Option<&[u8]> {
        let l = self.lumps.get(lump)?;
        if l.size < 0 {
            return None;
        }
        let size = l.size as usize;
        let pos = l.position as usize;
        let bytes = &self.files[l.file].bytes;
        let end = pos.checked_add(size)?;
        if end > bytes.len() {
            // W_ReadLump: "only read %i of %i" -> I_Error in the reference.
            return None;
        }
        Some(&bytes[pos..end])
    }

    /// The 8 stored name bytes of a lump, for the trace's `%.8s`.
    pub fn lump_name(&self, lump: usize) -> Option<[u8; 8]> {
        self.lumps.get(lump).map(|l| l.name)
    }
}

/// `strcasecmp(filename+strlen(filename)-3, "wad")`: the last three bytes
/// of the path, case-insensitively. Short paths cannot be WADs. IWAD and
/// file names are ASCII in every case the checks generate, so the lossy
/// conversion is exact for them.
fn filename_len_is_wad(filename: &Path) -> bool {
    let name = filename.to_string_lossy();
    let b = name.as_bytes();
    b.len() >= 3 && b[b.len() - 3..].eq_ignore_ascii_case(b"wad")
}

/// `M_ExtractFileBase` (`m_misc.c`): the part after the last '/', upper
/// case, up to 8 bytes, stopping at the first '.', zero-padded.
fn extract_file_base(path: &Path, dest: &mut [u8; 8]) {
    let text = path.to_string_lossy();
    let src = text.as_bytes();
    // Back up until a '/' or the start.
    let mut i = src.len();
    while i > 0 && src[i - 1] != b'/' {
        i -= 1;
    }
    for d in dest.iter_mut() {
        *d = 0;
    }
    let mut len = 0;
    while i < src.len() && src[i] != b'.' {
        if len >= 8 {
            break;
        }
        dest[len] = src[i].to_ascii_uppercase();
        len += 1;
        i += 1;
    }
}

/// `strncasecmp(stored, name, 8) == 0`: compare up to 8 bytes ignoring
/// ASCII case, stopping when either side reaches a NUL (both NUL means
/// equal). In the C locale the case tables are the identity outside ASCII
/// letters, so ASCII folding is exact for every byte value.
fn name_matches(stored: &[u8; 8], name: &[u8]) -> bool {
    for i in 0..8 {
        let a = stored[i];
        let b = *name.get(i).unwrap_or(&0);
        if a == 0 || b == 0 {
            return a == 0 && b == 0;
        }
        if a.to_ascii_lowercase() != b.to_ascii_lowercase() {
            return false;
        }
    }
    true
}

fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// What went wrong, as far as the headless runner cares (the reference
/// `die`s or `I_Error`s; the runner turns these into exit code 2).
#[derive(Debug)]
pub enum WadError {
    /// The file could not be opened ("couldn't open %s").
    Open,
    /// Not a WAD, or its directory does not fit in the file.
    BadWad,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_harness() {
        assert_eq!(fnv1a(b""), 0xcbf29ce484222325);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
        assert_eq!(fnv1a(b"PLAYPAL"), 0x164a_3206_9893_de5c);
        let all: Vec<u8> = (0..=255u8).collect();
        assert_eq!(fnv1a(&all), 4774620800949106213);
    }

    #[test]
    fn strncasecmp_semantics() {
        let mut n = [0u8; 8];
        n[..7].copy_from_slice(b"PLAYPAL");
        assert!(name_matches(&n, b"PLAYPAL"));
        assert!(name_matches(&n, b"playpal"));
        assert!(name_matches(&n, b"PlayPal"));
        // Stops at NUL on the query side: a prefix does not match.
        assert!(!name_matches(&n, b"PLAY"));
        // ...and a shorter stored name only matches an equal prefix.
        let mut m = [0u8; 8];
        m[..3].copy_from_slice(b"MAP");
        assert!(name_matches(&m, b"MAP"));
        assert!(name_matches(&m, b"map"));
        assert!(!name_matches(&m, b"MAP01"));
        assert!(!name_matches(&m, b"MA"));
        // Empty query matches only a NUL-named lump.
        let empty = [0u8; 8];
        assert!(name_matches(&empty, b""));
        assert!(!name_matches(&n, b""));
        // Eight bytes compare fully.
        let mut full = [0u8; 8];
        full.copy_from_slice(b"GENERIC1");
        assert!(name_matches(&full, b"generic1"));
        assert!(!name_matches(&full, b"GENERIC2"));
    }

    #[test]
    fn file_base_extraction() {
        let mut dest = [0u8; 8];
        extract_file_base(Path::new("/opt/freedoom/freedoom1.wad"), &mut dest);
        assert_eq!(&dest, b"FREEDOOM");
        extract_file_base(Path::new("short.wad"), &mut dest);
        assert_eq!(&dest, b"SHORT\0\0\0");
        extract_file_base(Path::new("a.b.c"), &mut dest);
        assert_eq!(&dest, b"A\0\0\0\0\0\0\0");
        extract_file_base(Path::new("dir/file"), &mut dest);
        assert_eq!(&dest, b"FILE\0\0\0\0");
    }

    fn write_test_wad(dir: &std::path::Path, name: &str, lumps: &[(&[u8], &[u8; 8])]) -> std::path::PathBuf {
        // Build a minimal PWAD: header, lump data, directory.
        let mut data: Vec<u8> = Vec::new();
        let mut dir_entries: Vec<(i32, i32, [u8; 8])> = Vec::new();
        for (payload, lname) in lumps {
            // Positions are from the start of the file, as in a real WAD.
            let pos = (12 + data.len()) as i32;
            data.extend_from_slice(payload);
            dir_entries.push((pos, payload.len() as i32, **lname));
        }
        let info_ofs = 12 + data.len() as i32;
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(b"PWAD");
        out.extend_from_slice(&(dir_entries.len() as i32).to_le_bytes());
        out.extend_from_slice(&info_ofs.to_le_bytes());
        out.extend_from_slice(&data);
        for (pos, size, lname) in &dir_entries {
            out.extend_from_slice(&pos.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(lname);
        }
        let path = dir.join(name);
        std::fs::write(&path, &out).unwrap();
        path
    }

    #[test]
    fn add_file_and_lookup() {
        let dir = std::env::temp_dir().join("doomgeneric-rs-wad-test");
        std::fs::create_dir_all(&dir).unwrap();
        let p1 = write_test_wad(&dir, "one.wad", &[
            (b"hello", b"ALUMP\0\0\0"),
            (b"world!", b"BLUMP\0\0\0"),
        ]);
        let p2 = write_test_wad(&dir, "two.wad", &[
            (b"second", b"ALUMP\0\0\0"), // duplicate name, later file wins
        ]);

        let mut w = Wads::new();
        w.add_file(&p1).unwrap();
        assert_eq!(w.num_lumps(), 2);
        // Backwards scan: the last match wins.
        assert_eq!(w.check_num_for_name(b"ALUMP"), 0);
        assert_eq!(w.check_num_for_name(b"blump"), 1);
        assert_eq!(w.check_num_for_name(b"MISSING"), -1);
        // Prefix does not match.
        assert_eq!(w.check_num_for_name(b"AL"), -1);

        w.add_file(&p2).unwrap();
        assert_eq!(w.num_lumps(), 3);
        assert_eq!(w.check_num_for_name(b"alump"), 2);

        assert_eq!(w.lump_length(0), Some(5));
        assert_eq!(w.lump_data(0), Some(&b"hello"[..]));
        assert_eq!(w.lump_data(1), Some(&b"world!"[..]));
        assert_eq!(w.lump_data(2), Some(&b"second"[..]));
        assert_eq!(w.lump_name(1), Some(*b"BLUMP\0\0\0"));

        // Extension check is case-insensitive on the last three bytes.
        let up = dir.join("THREE.WAD");
        std::fs::copy(&p1, &up).unwrap();
        let mut w2 = Wads::new();
        w2.add_file(&up).unwrap();
        assert_eq!(w2.num_lumps(), 2);

        // A non-.wad file becomes one lump named after its base.
        let single = dir.join("notes.txt");
        std::fs::write(&single, b"single lump body").unwrap();
        let mut w3 = Wads::new();
        w3.add_file(&single).unwrap();
        assert_eq!(w3.num_lumps(), 1);
        assert_eq!(w3.check_num_for_name(b"NOTES"), 0);
        assert_eq!(w3.lump_length(0), Some(16));
        assert_eq!(w3.lump_data(0), Some(&b"single lump body"[..]));

        // Bad files.
        let bad = dir.join("bad.wad");
        std::fs::write(&bad, b"XXXX....").unwrap();
        let mut w4 = Wads::new();
        assert!(matches!(w4.add_file(&bad), Err(WadError::BadWad)));
        assert!(matches!(w4.add_file(&dir.join("nope.wad")), Err(WadError::Open)));

        std::fs::remove_dir_all(&dir).ok();
    }
}