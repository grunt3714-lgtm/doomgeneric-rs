//! WAD file reading (w_wad.c, w_file.c): the lump directory, the name hash
//! table and the lump cache.
//!
//! doomgeneric opens WADs with the stdio file class unless `-mmap` is given
//! (w_file.c: `W_OpenFile`), so `mapped == NULL` and `W_CacheLumpNum` takes
//! the `Z_Malloc` + `W_ReadLump` path: cached lumps are zone copies. The port
//! memoizes those copies in `lump_cache`; the zone tag is not observable
//! (nothing is evicted at title-screen scale), so it is accepted and dropped.
//!
//! `wrap_z_zone.c` (the harness) gives every zone block 256 trailing zero
//! bytes, so out-of-bounds reads return 0. Nothing on the title path reads
//! past a lump, but [`Wads::lump_byte`] keeps the promise anyway.

use std::fs;
use std::io;

/// Zone tags (z_zone.h). doomgeneric never frees zone blocks, so tag values
/// are unobservable and [`Wads::cache_lump_num`] drops them; the numbers are
/// placeholders, not the C values.
pub const PU_STATIC: i32 = 1;
pub const PU_CACHE: i32 = 2;

/// One directory entry: where a lump lives and its (up to 8 byte) name.
#[derive(Clone)]
pub struct LumpInfo {
    /// Index into `Wads::files`.
    pub file: usize,
    pub position: i32,
    pub size: i32,
    pub name: [u8; 8],
    /// Hash-chain link (`lumpinfo[i].next`), -1 for none.
    pub next: i32,
}

impl LumpInfo {
    /// The name as C sees it: bytes up to the first NUL.
    pub fn name_bytes(&self) -> &[u8] {
        let n = self.name.iter().position(|&c| c == 0).unwrap_or(8);
        &self.name[..n]
    }
}

/// All loaded files and their lumps in load order (`lumpinfo`, `numlumps`).
#[derive(Default)]
pub struct Wads {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<LumpInfo>,
    /// `lump_cache`: the Z_Malloc'd copy of each lump, if cached.
    lump_cache: Vec<Option<Vec<u8>>>,
    /// `lumphash`: bucket -> first lump index, None before W_GenerateHashTable.
    lumphash: Option<Vec<i32>>,
}

fn le32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Wads {
    pub fn new() -> Self {
        Self::default()
    }

    /// `numlumps`.
    pub fn num_lumps(&self) -> usize {
        self.lumps.len()
    }

    /// `W_AddFile`: a `.wad` file adds its directory; any other file is one lump
    /// named after the file's base name.
    pub fn add_file(&mut self, path: &str) -> io::Result<()> {
        let data = fs::read(path)?;
        let file = self.files.len();
        let is_wad = path.len() >= 3 && path.as_bytes()[path.len() - 3..].eq_ignore_ascii_case(b"wad");
        if !is_wad {
            let base = path.rsplit('/').next().unwrap_or(path);
            let base = base.split('.').next().unwrap_or(base);
            let mut name = [0u8; 8];
            for (d, s) in name.iter_mut().zip(base.bytes()) {
                *d = s.to_ascii_uppercase();
            }
            self.lumps.push(LumpInfo { file, position: 0, size: data.len() as i32, name, next: -1 });
            self.files.push(data);
            return Ok(());
        }
        let bad = |m: &str| io::Error::new(io::ErrorKind::InvalidData, format!("{path}: {m}"));
        if data.len() < 12 {
            return Err(bad("too short for a WAD header"));
        }
        if &data[0..4] != b"IWAD" && &data[0..4] != b"PWAD" {
            return Err(bad("doesn't have IWAD or PWAD id"));
        }
        let numlumps = le32(&data, 4);
        let infotableofs = le32(&data, 8);
        if numlumps < 0 || infotableofs < 0 {
            return Err(bad("bad directory"));
        }
        let (n, ofs) = (numlumps as usize, infotableofs as usize);
        if ofs.checked_add(n * 16).is_none_or(|end| end > data.len()) {
            return Err(bad("directory runs past the end of the file"));
        }
        for i in 0..n {
            let e = ofs + i * 16;
            let mut name = [0u8; 8];
            name.copy_from_slice(&data[e + 8..e + 16]);
            // strncpy: nothing after the first NUL.
            if let Some(z) = name.iter().position(|&c| c == 0) {
                name[z..].fill(0);
            }
            self.lumps.push(LumpInfo {
                file,
                position: le32(&data, e),
                size: le32(&data, e + 4),
                name,
                next: -1,
            });
        }
        self.files.push(data);
        Ok(())
    }

    /// `W_LumpNameHash`: djb2 modded to 8 bytes, `toupper`ed.
    pub fn lump_name_hash(name: &[u8; 8]) -> u32 {
        let mut result: u32 = 5381;
        for &c in name.iter().take(8) {
            if c == 0 {
                break;
            }
            result = ((result << 5) ^ result) ^ ((c as char).to_ascii_uppercase() as u32);
        }
        result
    }

    /// `W_GenerateHashTable`: bucket chains, last lump inserted is first.
    pub fn generate_hash_table(&mut self) {
        let n = self.lumps.len();
        if n == 0 {
            self.lumphash = None;
            return;
        }
        let mut buckets = vec![-1i32; n];
        for i in 0..n {
            let hash = (Self::lump_name_hash(&self.lumps[i].name) as usize) % n;
            self.lumps[i].next = buckets[hash];
            buckets[hash] = i as i32;
        }
        self.lumphash = Some(buckets);
    }

    /// C `strncasecmp(a, b, 8)` over NUL-terminated 8-byte names: compare
    /// case-insensitively until a difference or 8 bytes; a NUL against a
    /// non-NUL is a difference, NUL against NUL ends the comparison equal.
    fn name_eq8(a: &[u8; 8], b: &[u8]) -> bool {
        for i in 0..8 {
            let x = a[i];
            let y = *b.get(i).unwrap_or(&0);
            if x.to_ascii_lowercase() != y.to_ascii_lowercase() {
                return false;
            }
            if x == 0 {
                return true;
            }
        }
        true
    }

    /// `W_CheckNumForName`: hash chain when the table exists, else the
    /// backwards linear scan; either way the last lump with that name wins.
    pub fn check_num_for_name(&self, name: &[u8]) -> i32 {
        let mut nb = [0u8; 8];
        for (d, s) in nb.iter_mut().zip(name.iter().take(8)) {
            *d = *s;
        }
        if let Some(buckets) = &self.lumphash {
            // The C hash is `unsigned int`: the modulo never goes negative.
            let mut hash = Self::lump_name_hash(&nb) % (self.lumps.len() as u32);
            let mut cur = buckets[hash as usize];
            while cur >= 0 {
                if Self::name_eq8(&self.lumps[cur as usize].name, name) {
                    return cur;
                }
                cur = self.lumps[cur as usize].next;
            }
            return -1;
        }
        for (i, l) in self.lumps.iter().enumerate().rev() {
            if Self::name_eq8(&l.name, name) {
                return i as i32;
            }
        }
        -1
    }

    /// `W_GetNumForName`: check, else `I_Error`.
    pub fn get_num_for_name(&self, name: &[u8]) -> usize {
        let i = self.check_num_for_name(name);
        if i < 0 {
            let s = String::from_utf8_lossy(name).into_owned();
            crate::engine::i_error(&format!("W_GetNumForName: {s} not found!"));
        }
        i as usize
    }

    /// `W_LumpLength`.
    pub fn lump_length(&self, lump: usize) -> i32 {
        self.lumps[lump].size
    }

    /// `W_LumpName`.
    pub fn lump_name(&self, lump: usize) -> [u8; 8] {
        self.lumps[lump].name
    }

    /// `W_ReadLump`: the lump's bytes straight from the file.
    pub fn read_lump(&self, lump: usize) -> io::Result<&[u8]> {
        let l = &self.lumps[lump];
        let file = &self.files[l.file];
        let (pos, size) = (l.position.max(0) as usize, l.size.max(0) as usize);
        pos.checked_add(size)
            .and_then(|end| file.get(pos..end))
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, format!("W_ReadLump: short read on lump {lump}")))
    }

    /// `W_CacheLumpNum`: the cached copy, loading it into the "zone" on first
    /// use. Returns the lump index; [`Wads::lump_data`] then hands out bytes.
    pub fn cache_lump_num(&mut self, lump: usize, _tag: i32) {
        if lump >= self.lumps.len() {
            crate::engine::i_error(&format!("W_CacheLumpNum: {lump} >= numlumps"));
        }
        if self.lump_cache.get(lump).and_then(|c| c.as_ref()).is_some() {
            return;
        }
        let data = match self.read_lump(lump) {
            Ok(d) => d.to_vec(),
            Err(e) => crate::engine::i_error(&format!("W_CacheLumpNum: {e}")),
        };
        if self.lump_cache.len() <= lump {
            self.lump_cache.resize(lump + 1, None);
        }
        self.lump_cache[lump] = Some(data);
    }

    /// `W_CacheLumpName`.
    pub fn cache_lump_name(&mut self, name: &[u8], tag: i32) -> usize {
        let l = self.get_num_for_name(name);
        self.cache_lump_num(l, tag);
        l
    }

    /// The cached bytes of a lump (it must have been cached first).
    ///
    /// Out-of-bounds reads answer 0, the `wrap_z_zone` contract.
    pub fn lump_data(&self, lump: usize) -> &[u8] {
        match self.lump_cache.get(lump).and_then(|c| c.as_ref()) {
            Some(d) => d,
            None => crate::engine::i_error(&format!("lump {lump} read before caching")),
        }
    }

    /// `Wads::lump_byte`: one byte, 0 past the end (wrap semantics).
    pub fn lump_byte(data: &[u8], i: usize) -> u8 {
        data.get(i).copied().unwrap_or(0)
    }

    /// `W_ReleaseLumpNum`: doomgeneric just re-tags the zone block; with no
    /// eviction in the port there is nothing to do.
    pub fn release_lump_num(&mut self, _lump: usize) {}
}