//! The level geometry `P_SetupLevel` builds (p_setup.c, r_defs.h) and
//! `R_PointInSubsector` (r_main.c).
//!
//! Pointers of the original become indices: `Option<usize>` where the C
//! pointer may be NULL. Lumps are read as the zone gives them: bytes past a
//! lump's end read as zero.

use crate::fixed::{fixed_div, fixed_mul, Fixed, FRACBITS};
use crate::rdata::RenderData;
use crate::wad::{Wad, WadError};

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAXRADIUS: Fixed = 32 << FRACBITS;
pub const NF_SUBSECTOR: u16 = 0x8000;

pub const ML_BLOCKING: i16 = 1;
pub const ML_TWOSIDED: i16 = 4;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

// Lump order of a map (doomdata.h).
const ML_THINGS: i32 = 1;
const ML_LINEDEFS: i32 = 2;
const ML_SIDEDEFS: i32 = 3;
const ML_VERTEXES: i32 = 4;
const ML_SEGS: i32 = 5;
const ML_SSECTORS: i32 = 6;
const ML_NODES: i32 = 7;
const ML_SECTORS: i32 = 8;
const ML_REJECT: i32 = 9;
const ML_BLOCKMAP: i32 = 10;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    /// Thinker id of the mobj that made the last noise.
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    /// First mobj (thinker id) of the sector's thing list.
    pub thinglist: Option<usize>,
    /// Thinker id of the sector's active mover.
    pub specialdata: Option<usize>,
    /// Indices into `Level::lines`.
    pub lines: Vec<usize>,
}

impl Sector {
    pub fn linecount(&self) -> i32 {
        self.lines.len() as i32
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeType {
    Horizontal = 0,
    Vertical = 1,
    Positive = 2,
    Negative = 3,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i16; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    pub validcount: i32,
    pub specialdata: Option<usize>,
}

/// A seg's back sector: none, a sector, or the "glass hack" sector the
/// original reads from address 0 (`GetSectorAtNullAddress`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackSector {
    None,
    Sector(usize),
    Null,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: u32,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: BackSector,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: i16,
    pub firstline: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

/// A thing of the THINGS lump, fields in host order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Debug, Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    /// The BLOCKMAP lump as shorts (`blockmaplump`); the offsets table
    /// (`blockmap`) starts at index 4.
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    /// First mobj (thinker id) of every block's thing chain.
    pub blocklinks: Vec<Option<usize>>,
    /// The reject matrix, `(numsectors^2 + 7) / 8` bytes (padded as the
    /// original pads a short lump).
    pub rejectmatrix: Vec<u8>,
    pub totallines: i32,
    pub things: Vec<MapThing>,
}

fn short(d: &[u8], i: usize) -> i16 {
    let b = |k: usize| d.get(k).copied().unwrap_or(0);
    i16::from_le_bytes([b(i), b(i + 1)])
}

fn name8(d: &[u8], i: usize) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (k, c) in n.iter_mut().enumerate() {
        *c = d.get(i + k).copied().unwrap_or(0);
    }
    n
}

fn err(msg: String) -> WadError {
    WadError(msg)
}

/// `R_PointOnSide`.
pub fn point_on_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    // Try to quickly decide by looking at sign bits.
    if (node.dy ^ node.dx ^ dx ^ dy) < 0 {
        if (node.dy ^ dx) < 0 {
            // (left is negative)
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left {
        // front side
        return 0;
    }
    // back side
    1
}

impl Level {
    /// `P_SetupLevel`'s loading steps, in the original's order, for the map
    /// whose marker lump is `lumpnum`. Things are read but not spawned.
    pub fn load(wad: &mut Wad, rd: &RenderData, lumpnum: i32) -> Result<Level, WadError> {
        let mut l = Level::default();
        l.load_blockmap(wad, lumpnum + ML_BLOCKMAP)?;
        l.load_vertexes(wad, lumpnum + ML_VERTEXES)?;
        l.load_sectors(wad, rd, lumpnum + ML_SECTORS)?;
        l.load_sidedefs(wad, rd, lumpnum + ML_SIDEDEFS)?;
        l.load_linedefs(wad, lumpnum + ML_LINEDEFS)?;
        l.load_subsectors(wad, lumpnum + ML_SSECTORS)?;
        l.load_nodes(wad, lumpnum + ML_NODES)?;
        l.load_segs(wad, lumpnum + ML_SEGS)?;
        l.group_lines()?;
        l.load_reject(wad, lumpnum + ML_REJECT)?;
        l.load_things(wad, lumpnum + ML_THINGS)?;
        Ok(l)
    }

    fn lump(wad: &mut Wad, lump: i32) -> Result<Vec<u8>, WadError> {
        Ok(wad.cache_lump_num(lump)?.to_vec())
    }

    /// `P_LoadVertexes`.
    fn load_vertexes(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 4;
        self.vertexes = (0..n)
            .map(|i| Vertex {
                x: i32::from(short(&d, i * 4)) << FRACBITS,
                y: i32::from(short(&d, i * 4 + 2)) << FRACBITS,
            })
            .collect();
        Ok(())
    }

    /// `P_LoadSectors`.
    fn load_sectors(&mut self, wad: &mut Wad, rd: &RenderData, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 26;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let b = i * 26;
            v.push(Sector {
                floorheight: i32::from(short(&d, b)) << FRACBITS,
                ceilingheight: i32::from(short(&d, b + 2)) << FRACBITS,
                floorpic: rd.flat_num_for_name(wad, &name8(&d, b + 4))? as i16,
                ceilingpic: rd.flat_num_for_name(wad, &name8(&d, b + 12))? as i16,
                lightlevel: short(&d, b + 20),
                special: short(&d, b + 22),
                tag: short(&d, b + 24),
                ..Sector::default()
            });
        }
        self.sectors = v;
        Ok(())
    }

    /// `P_LoadSideDefs`.
    fn load_sidedefs(&mut self, wad: &mut Wad, rd: &RenderData, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 30;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let b = i * 30;
            let sec = short(&d, b + 28);
            if sec < 0 || sec as usize >= self.sectors.len() {
                return Err(err(format!("P_LoadSideDefs: bad sector {sec} on side {i}")));
            }
            v.push(Side {
                textureoffset: i32::from(short(&d, b)) << FRACBITS,
                rowoffset: i32::from(short(&d, b + 2)) << FRACBITS,
                toptexture: rd.texture_num_for_name(&name8(&d, b + 4))? as i16,
                bottomtexture: rd.texture_num_for_name(&name8(&d, b + 12))? as i16,
                midtexture: rd.texture_num_for_name(&name8(&d, b + 20))? as i16,
                sector: sec as usize,
            });
        }
        self.sides = v;
        Ok(())
    }

    fn side_sector(&self, sidenum: i16) -> Result<Option<usize>, WadError> {
        if sidenum == -1 {
            return Ok(None);
        }
        match self.sides.get(sidenum as u16 as usize) {
            Some(s) if sidenum >= 0 => Ok(Some(s.sector)),
            _ => Err(err(format!("side {sidenum} out of range"))),
        }
    }

    /// `P_LoadLineDefs`.
    fn load_linedefs(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 14;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let b = i * 14;
            let iv1 = short(&d, b) as u16 as usize;
            let iv2 = short(&d, b + 2) as u16 as usize;
            let (Some(&v1), Some(&v2)) = (self.vertexes.get(iv1), self.vertexes.get(iv2)) else {
                return Err(err(format!("P_LoadLineDefs: bad vertex on line {i}")));
            };
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let mut bbox = [0; 4];
            if v1.x < v2.x {
                bbox[BOXLEFT] = v1.x;
                bbox[BOXRIGHT] = v2.x;
            } else {
                bbox[BOXLEFT] = v2.x;
                bbox[BOXRIGHT] = v1.x;
            }
            if v1.y < v2.y {
                bbox[BOXBOTTOM] = v1.y;
                bbox[BOXTOP] = v2.y;
            } else {
                bbox[BOXBOTTOM] = v2.y;
                bbox[BOXTOP] = v1.y;
            }
            let sidenum = [short(&d, b + 10), short(&d, b + 12)];
            v.push(Line {
                v1: iv1,
                v2: iv2,
                dx,
                dy,
                flags: short(&d, b + 4),
                special: short(&d, b + 6),
                tag: short(&d, b + 8),
                sidenum,
                bbox,
                slopetype,
                frontsector: self.side_sector(sidenum[0])?,
                backsector: self.side_sector(sidenum[1])?,
                validcount: 0,
                specialdata: None,
            });
        }
        self.lines = v;
        Ok(())
    }

    /// `P_LoadSubsectors`.
    fn load_subsectors(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 4;
        self.subsectors = (0..n)
            .map(|i| Subsector { sector: 0, numlines: short(&d, i * 4), firstline: short(&d, i * 4 + 2) })
            .collect();
        Ok(())
    }

    /// `P_LoadNodes`.
    fn load_nodes(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 28;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let b = i * 28;
            let mut no = Node {
                x: i32::from(short(&d, b)) << FRACBITS,
                y: i32::from(short(&d, b + 2)) << FRACBITS,
                dx: i32::from(short(&d, b + 4)) << FRACBITS,
                dy: i32::from(short(&d, b + 6)) << FRACBITS,
                ..Node::default()
            };
            for j in 0..2 {
                no.children[j] = short(&d, b + 24 + j * 2) as u16;
                for k in 0..4 {
                    no.bbox[j][k] = i32::from(short(&d, b + 8 + j * 8 + k * 2)) << FRACBITS;
                }
            }
            v.push(no);
        }
        self.nodes = v;
        Ok(())
    }

    /// `P_LoadSegs`.
    fn load_segs(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 12;
        let mut v = Vec::with_capacity(n);
        for i in 0..n {
            let b = i * 12;
            let v1 = short(&d, b) as u16 as usize;
            let v2 = short(&d, b + 2) as u16 as usize;
            let linedef = short(&d, b + 6) as u16 as usize;
            let side = short(&d, b + 8);
            let Some(ldef) = self.lines.get(linedef) else {
                return Err(err(format!("P_LoadSegs: bad linedef on seg {i}")));
            };
            if v1 >= self.vertexes.len() || v2 >= self.vertexes.len() || !(0..2).contains(&side) {
                return Err(err(format!("P_LoadSegs: bad seg {i}")));
            }
            let sidedef = ldef.sidenum[side as usize];
            let Some(sd) = self.sides.get(sidedef as u16 as usize).filter(|_| sidedef >= 0) else {
                return Err(err(format!("P_LoadSegs: bad side on seg {i}")));
            };
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let sidenum = ldef.sidenum[(side ^ 1) as usize];
                if sidenum < 0 || sidenum as usize >= self.sides.len() {
                    BackSector::Null
                } else {
                    BackSector::Sector(self.sides[sidenum as usize].sector)
                }
            } else {
                BackSector::None
            };
            v.push(Seg {
                v1,
                v2,
                offset: i32::from(short(&d, b + 10)) << 16,
                angle: (i32::from(short(&d, b + 4)) << 16) as u32,
                sidedef: sidedef as usize,
                linedef,
                frontsector: sd.sector,
                backsector,
            });
        }
        self.segs = v;
        Ok(())
    }

    /// `P_LoadBlockMap`.
    fn load_blockmap(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let count = d.len() / 2;
        self.blockmaplump = (0..count).map(|i| short(&d, i * 2)).collect();
        let h = |i: usize| self.blockmaplump.get(i).copied().unwrap_or(0);
        self.bmaporgx = i32::from(h(0)) << FRACBITS;
        self.bmaporgy = i32::from(h(1)) << FRACBITS;
        self.bmapwidth = i32::from(h(2));
        self.bmapheight = i32::from(h(3));
        let n = (self.bmapwidth * self.bmapheight).max(0) as usize;
        self.blocklinks = vec![None; n];
        Ok(())
    }

    /// `blockmap[i]`: the offset (in shorts, from `blockmaplump`) of block
    /// `i`'s line list.
    pub fn blockmap_offset(&self, i: usize) -> i16 {
        self.blockmaplump.get(4 + i).copied().unwrap_or(0)
    }

    /// `blockmaplump[i]`, zero past the lump's end.
    pub fn blockmap_short(&self, i: i64) -> i16 {
        if i < 0 {
            return 0;
        }
        self.blockmaplump.get(i as usize).copied().unwrap_or(0)
    }

    /// `P_GroupLines`.
    fn group_lines(&mut self) -> Result<(), WadError> {
        // look up sector number for each subsector
        for i in 0..self.subsectors.len() {
            let first = self.subsectors[i].firstline as u16 as usize;
            let Some(seg) = self.segs.get(first) else {
                return Err(err(format!("P_GroupLines: bad firstline on subsector {i}")));
            };
            self.subsectors[i].sector = self.sides[seg.sidedef].sector;
        }
        // count number of lines in each sector, then assign them in order
        self.totallines = 0;
        for i in 0..self.lines.len() {
            let (front, back) = (self.lines[i].frontsector, self.lines[i].backsector);
            self.totallines += 1;
            let Some(f) = front else {
                return Err(err(format!("P_GroupLines: line {i} has no front sector")));
            };
            self.sectors[f].lines.push(i);
            if let Some(b) = back {
                if b != f {
                    self.sectors[b].lines.push(i);
                    self.totallines += 1;
                }
            }
        }
        // Generate bounding boxes for sectors
        for i in 0..self.sectors.len() {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &self.sectors[i].lines {
                let l = &self.lines[li];
                for v in [self.vertexes[l.v1], self.vertexes[l.v2]] {
                    add_to_box(&mut bbox, v.x, v.y);
                }
            }
            let s = &mut self.sectors[i];
            // set the degenmobj_t to the middle of the bounding box
            s.soundorg.0 = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
            s.soundorg.1 = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            // adjust bounding box to map blocks
            let mut block = bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            block = if block >= self.bmapheight { self.bmapheight - 1 } else { block };
            s.blockbox[BOXTOP] = block;
            block = bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXBOTTOM] = block;
            block = bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
            block = if block >= self.bmapwidth { self.bmapwidth - 1 } else { block };
            s.blockbox[BOXRIGHT] = block;
            block = bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXLEFT] = block;
        }
        Ok(())
    }

    /// `P_LoadReject` (with `PadRejectArray` for a short lump).
    fn load_reject(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let ns = self.sectors.len();
        let minlength = (ns * ns + 7) / 8;
        let d = Self::lump(wad, lump)?;
        let mut m = vec![0u8; minlength];
        if d.len() >= minlength {
            m.copy_from_slice(&d[..minlength]);
        } else {
            m[..d.len()].copy_from_slice(&d);
            let pad: [u32; 4] =
                [((self.totallines as u32).wrapping_mul(4).wrapping_add(3) & !3).wrapping_add(24), 0, 50, 0x1d4a11];
            // Past the 16 pad bytes the original memsets 0xf00, i.e. 0.
            for (i, b) in m[d.len()..].iter_mut().take(16).enumerate() {
                *b = (pad[i / 4] >> ((i % 4) * 8)) as u8;
            }
        }
        self.rejectmatrix = m;
        Ok(())
    }

    /// The THINGS lump (`P_LoadThings` spawns them; see `World`).
    fn load_things(&mut self, wad: &mut Wad, lump: i32) -> Result<(), WadError> {
        let d = Self::lump(wad, lump)?;
        let n = d.len() / 10;
        self.things = (0..n)
            .map(|i| {
                let b = i * 10;
                MapThing {
                    x: short(&d, b),
                    y: short(&d, b + 2),
                    angle: short(&d, b + 4),
                    type_: short(&d, b + 6),
                    options: short(&d, b + 8),
                }
            })
            .collect();
        Ok(())
    }

    /// `R_PointInSubsector`.
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        // single subsector is a special case
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = point_on_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }

    /// `getNextSector`.
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) {
            return l.backsector;
        }
        l.frontsector
    }
}

/// `M_AddToBox`.
pub fn add_to_box(b: &mut [Fixed; 4], x: Fixed, y: Fixed) {
    if x < b[BOXLEFT] {
        b[BOXLEFT] = x;
    } else if x > b[BOXRIGHT] {
        b[BOXRIGHT] = x;
    }
    if y < b[BOXBOTTOM] {
        b[BOXBOTTOM] = y;
    } else if y > b[BOXTOP] {
        b[BOXTOP] = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_and_boxes() {
        let n = Node { x: 0, y: 0, dx: 0, dy: 10 << FRACBITS, ..Node::default() };
        assert_eq!(point_on_side(-5, 3, &n), 1);
        assert_eq!(point_on_side(5, 3, &n), 0);
        let n = Node { x: 0, y: 0, dx: 3 << FRACBITS, dy: 2 << FRACBITS, ..Node::default() };
        assert_eq!(point_on_side(0, 5 << FRACBITS, &n), 1);
        assert_eq!(point_on_side(5 << FRACBITS, 0, &n), 0);
        let mut b = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
        add_to_box(&mut b, 3, -4);
        add_to_box(&mut b, -1, 7);
        // The original's else-if: a point left of the box never moves the
        // right edge, even when the box is still empty.
        assert_eq!(b, [7, -4, -1, i32::MIN]);
    }
}
