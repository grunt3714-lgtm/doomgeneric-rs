//! WAD file reading (w_wad.c, w_file.c): the lump directory and lump data.

use std::fs;
use std::io;

/// One directory entry: where a lump lives and its (up to 8 byte) name.
#[derive(Clone)]
pub struct LumpInfo {
    /// Index into `Wads::files`.
    pub file: usize,
    pub position: i32,
    pub size: i32,
    pub name: [u8; 8],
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
            self.lumps.push(LumpInfo { file, position: 0, size: data.len() as i32, name });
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
            self.lumps.push(LumpInfo { file, position: le32(&data, e), size: le32(&data, e + 4), name });
        }
        self.files.push(data);
        Ok(())
    }

    /// `W_CheckNumForName`: the last lump whose name matches `name`
    /// (first 8 characters, ignoring case), or -1.
    pub fn check_num_for_name(&self, name: &[u8]) -> i32 {
        let want: Vec<u8> = name.iter().take(8).take_while(|&&c| c != 0).copied().collect();
        for (i, l) in self.lumps.iter().enumerate().rev() {
            if l.name_bytes().eq_ignore_ascii_case(&want) {
                return i as i32;
            }
        }
        -1
    }

    /// `W_LumpLength`.
    pub fn lump_length(&self, lump: usize) -> i32 {
        self.lumps[lump].size
    }

    /// `W_ReadLump`: the lump's bytes. Errors if the file is too short.
    pub fn read_lump(&self, lump: usize) -> io::Result<&[u8]> {
        let l = &self.lumps[lump];
        let file = &self.files[l.file];
        let (pos, size) = (l.position.max(0) as usize, l.size.max(0) as usize);
        pos.checked_add(size)
            .and_then(|end| file.get(pos..end))
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, format!("W_ReadLump: short read on lump {lump}")))
    }
}
