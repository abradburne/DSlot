//! Nintendo 3DS games as Pocket Native's kit builds them: a folder holding `game.3ds` (the
//! game's own files, decrypted) and `title.so` (its code rebuilt for the handheld). The game
//! is known by its folder; what it is called, its code and its icon come from the ROM.
//!
//! A `.3ds` is an NCSD image: `NCSD` at 0x100, its partitions' offsets and sizes at 0x120 in
//! media units (0x200 bytes shifted by the byte at 0x18E). The first partition is the game's
//! NCCH: `NCCH` at 0x100, the product code (`CTR-P-BALP`) at 0x150, flags at 0x188 (bit 2 of
//! the eighth: not encrypted), its ExeFS's offset at 0x1A0 in media units (shifted by the
//! seventh flag). The ExeFS lists up to ten files, 16 bytes each (name, offset after the
//! 0x200-byte header, size); `icon` is the SMDH: `SMDH`, then sixteen titles from 0x8 (0x200
//! bytes each: short, long and publisher, UTF-16; the second is English), and the 48 x 48
//! icon at 0x24C0, RGB565 in 8 x 8 tiles whose pixels go in Z order.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use super::tidy;
use crate::gfx::Img;

/// The ROM's name in a built game's folder.
const GAME: &str = "game.3ds";
/// The game's code rebuilt for the handheld, beside it.
const BUILT: &str = "title.so";

const SMDH_LEN: usize = 0x36C0;
const SMDH_ENGLISH: usize = 0x8 + 0x200;
const SMDH_ICON: usize = 0x24C0;
const ICON: usize = 48;

/// Whether `path` is named game.3ds, in any case.
pub fn is_game(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(GAME))
}

/// A built game: a folder in `Roms/3DS` holding `game.3ds` and `title.so`. The game is the
/// `game.3ds`, known by the folder's name. None for anything else: a ROM not built yet, a
/// folder of art.
pub fn built(entry: &fs::DirEntry) -> Option<(PathBuf, String)> {
    if !entry.file_type().ok()?.is_dir() {
        return None;
    }
    let dir = entry.path();
    let named = |name: &str| {
        fs::read_dir(&dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.is_file()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.eq_ignore_ascii_case(name))
            })
    };
    named(BUILT)?;
    Some((named(GAME)?, entry.file_name().to_str()?.to_owned()))
}

/// What the ROM says: the four letters of its product code, its English title's lines with
/// the publisher under them, and its icon, 32 x 32. A ROM that can't be read, or is still
/// encrypted, is named after its folder.
pub fn parse(path: &Path, stem: &str) -> (String, Vec<String>, Option<Img>) {
    let (code, smdh) = read(path).unwrap_or_default();
    let (title, icon) = match smdh.as_deref().and_then(smdh_parts) {
        Some((title, icon)) if !title.is_empty() => (title, Some(icon)),
        Some((_, icon)) => (vec![tidy(stem)], Some(icon)),
        None => (vec![tidy(stem)], None),
    };
    (code, title, icon)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The product code's four letters and the SMDH, where the ExeFS can be read.
fn read(path: &Path) -> Option<(String, Option<Vec<u8>>)> {
    let mut f = File::open(path).ok()?;
    let mut head = [0u8; 0x200];
    f.read_exact(&mut head).ok()?;
    // The game's NCCH: an image's first partition, or the file itself (a .cxi).
    let base = match &head[0x100..0x104] {
        b"NCSD" => {
            let unit = 0x200u64 << head[0x18E].min(16);
            let base = u32_at(&head, 0x120)? as u64 * unit;
            f.seek(SeekFrom::Start(base)).ok()?;
            f.read_exact(&mut head).ok()?;
            base
        }
        _ => 0,
    };
    if &head[0x100..0x104] != b"NCCH" {
        return None;
    }
    let product: String = head[0x150..0x160]
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as char)
        .collect();
    let code = product
        .rsplit('-')
        .next()
        .filter(|c| c.len() == 4 && c.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_default()
        .to_owned();
    // Still encrypted: its files can't be read.
    if head[0x18F] & 4 == 0 {
        return Some((code, None));
    }
    let unit = 0x200u64 << head[0x18E].min(16);
    let exefs = base + u32_at(&head, 0x1A0)? as u64 * unit;
    let smdh = (|| {
        let mut files = [0u8; 0x200];
        f.seek(SeekFrom::Start(exefs)).ok()?;
        f.read_exact(&mut files).ok()?;
        let entry = files[..160]
            .chunks_exact(16)
            .find(|e| e[..8] == *b"icon\0\0\0\0")?;
        let (offset, size) = (u32_at(entry, 8)? as u64, u32_at(entry, 12)? as usize);
        if size < SMDH_LEN {
            return None;
        }
        let mut smdh = vec![0u8; SMDH_LEN];
        f.seek(SeekFrom::Start(exefs + 0x200 + offset)).ok()?;
        f.read_exact(&mut smdh).ok()?;
        Some(smdh)
    })();
    Some((code, smdh))
}

/// An SMDH's English title (its short description's lines, then the publisher) and its icon.
fn smdh_parts(smdh: &[u8]) -> Option<(Vec<String>, Img)> {
    if smdh.len() < SMDH_LEN || &smdh[..4] != b"SMDH" {
        return None;
    }
    let text = |at: usize, len: usize| -> String {
        let units: Vec<u16> = smdh[at..at + len]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&units)
    };
    let mut title: Vec<String> = text(SMDH_ENGLISH, 0x80)
        .lines()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();
    let publisher = text(SMDH_ENGLISH + 0x180, 0x80).trim().to_owned();
    if !title.is_empty() && !publisher.is_empty() {
        title.push(publisher);
    }
    Some((title, icon(&smdh[SMDH_ICON..SMDH_ICON + ICON * ICON * 2])))
}

/// The 48 x 48 icon, RGB565 in 8 x 8 tiles of Z-ordered pixels, as 32 x 32 RGBA: each three
/// pixels across and down become two, the middle one shared between them.
fn icon(tiles: &[u8]) -> Img {
    let mut big = vec![[0u16; 3]; ICON * ICON];
    for (i, px) in tiles.chunks_exact(2).enumerate() {
        let (tile, within) = (i / 64, i % 64);
        // Z order: the even bits of the index are x, the odd ones y.
        let (mut x, mut y) = (0, 0);
        for bit in 0..3 {
            x |= (within >> (2 * bit) & 1) << bit;
            y |= (within >> (2 * bit + 1) & 1) << bit;
        }
        let (x, y) = ((tile % 6) * 8 + x, (tile / 6) * 8 + y);
        let c = u16::from_le_bytes([px[0], px[1]]);
        let (r, g, b) = (c >> 11, c >> 5 & 63, c & 31);
        big[y * ICON + x] = [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2];
    }
    // Two of three: the first takes the first pixel twice and the second once, the second
    // the second once and the third twice.
    const WEIGHTS: [[u16; 3]; 2] = [[2, 1, 0], [0, 1, 2]];
    let mut img = Img::new(32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let mut sum = [0u16; 3];
            for (dy, wy) in WEIGHTS[y % 2].iter().enumerate() {
                for (dx, wx) in WEIGHTS[x % 2].iter().enumerate() {
                    let from = big[(y / 2 * 3 + dy) * ICON + x / 2 * 3 + dx];
                    for (s, c) in sum.iter_mut().zip(from) {
                        *s += c * wy * wx;
                    }
                }
            }
            let px = &mut img.px[(y * 32 + x) * 4..][..4];
            for (p, s) in px.iter_mut().zip(sum) {
                *p = ((s + 4) / 9) as u8;
            }
            px[3] = 255;
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An image with one NCCH at media unit 0x20 whose ExeFS, a unit in, holds an SMDH.
    fn image(plain: bool) -> Vec<u8> {
        let (ncch, exefs) = (0x4000, 0x4200);
        let mut rom = vec![0u8; exefs + 0x400 + SMDH_LEN];
        rom[0x100..0x104].copy_from_slice(b"NCSD");
        rom[0x120..0x124].copy_from_slice(&0x20u32.to_le_bytes());
        rom[ncch + 0x100..ncch + 0x104].copy_from_slice(b"NCCH");
        rom[ncch + 0x150..ncch + 0x15A].copy_from_slice(b"CTR-P-BALP");
        rom[ncch + 0x18F] = if plain { 4 } else { 0 };
        rom[ncch + 0x1A0..ncch + 0x1A4].copy_from_slice(&1u32.to_le_bytes());
        // The ExeFS's second file, 0x200 bytes into its data.
        rom[exefs + 16..exefs + 20].copy_from_slice(b"icon");
        rom[exefs + 24..exefs + 28].copy_from_slice(&0x200u32.to_le_bytes());
        rom[exefs + 28..exefs + 32].copy_from_slice(&(SMDH_LEN as u32).to_le_bytes());
        let smdh = exefs + 0x400;
        rom[smdh..smdh + 4].copy_from_slice(b"SMDH");
        let mut put = |at: usize, text: &str| {
            for (i, u) in text.encode_utf16().enumerate() {
                rom[smdh + at + i * 2..][..2].copy_from_slice(&u.to_le_bytes());
            }
        };
        put(SMDH_ENGLISH, "Kirby\nTriple Deluxe");
        put(SMDH_ENGLISH + 0x180, "Nintendo");
        // The second pixel of the first tile (x 1, y 0) is red, the third (x 0, y 1) blue.
        rom[smdh + SMDH_ICON + 2..][..2].copy_from_slice(&0xF800u16.to_le_bytes());
        rom[smdh + SMDH_ICON + 4..][..2].copy_from_slice(&0x001Fu16.to_le_bytes());
        rom
    }

    #[test]
    fn a_rom_gives_its_code_title_and_icon() {
        let dir = std::env::temp_dir().join(format!("dslot-n3ds-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("game.3ds");
        fs::write(&path, image(true)).unwrap();
        let (code, title, icon) = parse(&path, "000400000010C000");
        assert_eq!(code, "BALP");
        assert_eq!(title, ["Kirby", "Triple Deluxe", "Nintendo"]);
        let icon = icon.expect("an icon");
        assert_eq!((icon.w, icon.h), (32, 32));
        // Three across and down become two: the first pixel is four parts of (0, 0), two each
        // of the red and the blue; the one right of it has two parts of the red only.
        assert_eq!(icon.px[..4], [57, 0, 57, 255]);
        assert_eq!(icon.px[4..8], [57, 0, 0, 255]);

        // Still encrypted: the code is in the clear, the rest takes the folder's name.
        fs::write(&path, image(false)).unwrap();
        let (code, title, icon) = parse(&path, "Kirby - Triple Deluxe (Europe)");
        assert_eq!(code, "BALP");
        assert_eq!(title, [tidy("Kirby - Triple Deluxe (Europe)")]);
        assert!(icon.is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_built_game_is_its_folder() {
        let root = std::env::temp_dir().join(format!("dslot-n3ds-built-{}", std::process::id()));
        let game = root.join("000400000010C000");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join("game.3ds"), b"").unwrap();
        let entry = || fs::read_dir(&root).unwrap().flatten().next().unwrap();
        // Not built yet: no title.so.
        assert!(built(&entry()).is_none());
        fs::write(game.join("title.so"), b"").unwrap();
        let (path, stem) = built(&entry()).unwrap();
        assert!(is_game(&path));
        assert_eq!(stem, "000400000010C000");
        fs::remove_dir_all(&root).unwrap();
    }

    /// The reader against a real ROM: `N3DS_ROM=<game.3ds> cargo test real_rom -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn real_rom() {
        let path = PathBuf::from(std::env::var("N3DS_ROM").expect("N3DS_ROM"));
        let (code, title, icon) = parse(&path, "stem");
        println!("{code} {title:?} icon {}", icon.is_some());
        assert!(icon.is_some());
    }
}
