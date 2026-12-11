//! The consoles DSlot has pages for, and what each one's ROMs say about themselves. DS: game
//! code, banner title and the 32x32 icon. GBA, GB and GBC: game code (where there is one) and
//! maker from the cartridge header, also inside a .zip; the name is the file's. SNES uses the
//! same filename rule, with its LoROM/HiROM/ExHiROM headers read by `snes`.

mod gbads;
mod ports;
mod snes;

pub use snes::north_american as snes_north_american;

use crate::gfx::Img;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Which shelf page a game is on, and which emulator the launcher gives it to. Each console has
/// its ROM folder (`Roms/<folder>`), file extension (or a .zip holding such a file), header
/// reader, cart shell and slot (`art.rs`) and box art (`Imgs/` beside its ROMs). A console gets
/// a page when an emulator for it is installed; where DSlot draws no cart for it (a Game & Watch
/// unit, a disk or a disc, or a cart it has no shell for yet), the page shows boxes alone.
///
/// `Apps` is not a console: it is the page of apps in `Roms/APPS` (nibkit::dslot::apps), there
/// when there is at least one, shown as a cover grid of their icons.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Console {
    Ds,
    Gba,
    /// Game Boy Advance games that GBA DS (github.com/kyannon/gba-ds) gives a second screen: a
    /// page of its own beside the GBA's, of the games in `Roms/GBA` whose cart codes are in its
    /// list (rom/gbads.rs). The same files as on the GBA page; its emulators, settings and
    /// saves go by `GBADS`.
    GbaDs,
    Gb,
    Gbc,
    Snes,
    Nes,
    /// The Famicom Disk System's disks: no carts.
    Fds,
    /// Nintendo's Virtual Boy, from `Roms/VB`: `.vb` and `.vboy` carts. No carts drawn.
    VirtualBoy,
    /// Nintendo's Pokémon Mini, from `Roms/POKE`: `.min` carts. No carts drawn.
    PokemonMini,
    /// The Nintendo 64: carts as `.z64`, `.n64` or `.v64` (one cart in three byte orders). No
    /// shell drawn: its page shows boxes.
    N64,
    MegaDrive,
    /// Sega's Mega-CD (Sega CD)'s discs, from `Roms/SEGACD`: no carts.
    MegaCd,
    /// Sega's 32X: Mega Drive-shaped carts, `.32x`.
    Sega32x,
    /// Sega's Pico: its carts (Storyware books) are Mega Drive dumps, so known by their folder,
    /// `Roms/PICO`. No carts drawn.
    Pico,
    /// The ColecoVision: carts, `.col`; a `.rom` or `.bin` is one by its folder, `Roms/COLECO`.
    ColecoVision,
    /// Mattel's Intellivision: carts, `.int`; a `.bin` or `.rom` by its folder, `Roms/INTV`.
    Intellivision,
    /// The Vectrex: carts, `.vec`; a `.gam` or `.bin` by its folder, `Roms/VECTREX`.
    Vectrex,
    MasterSystem,
    Sg1000,
    GameGear,
    /// Sega's Dreamcast's discs (GD-ROMs, and CDs), from `Roms/DREAMCAST`: no carts.
    Dreamcast,
    PcEngine,
    /// The PC Engine CD's discs: no carts.
    PcEngineCd,
    /// The PC Engine SuperGrafx's HuCards, from `Roms/SGFX`: `.sgx`, or `.pce` there (many
    /// dumps are named as the PC Engine's). No carts drawn, as for the PC Engine.
    SuperGrafx,
    /// NEC's PC-FX's discs, from `Roms/PCFX`: no carts.
    PcFx,
    /// The PlayStation's discs: no carts.
    PlayStation,
    /// The PlayStation Portable's UMDs (small discs in a shell), and its downloads (an
    /// EBOOT.PBP in a folder of its own): no carts.
    Psp,
    /// Atari's 2600 (VCS): `.a26` carts, or `.bin` in `Roms/A2600`. No cart shell drawn.
    Atari2600,
    /// Atari's 7800 ProSystem: `.a78` carts, or `.bin` in `Roms/A7800`. No cart shell drawn.
    Atari7800,
    Lynx,
    NeoGeoPocket,
    /// SNK's Neo Geo CD's discs, from `Roms/NEOCD`: no carts.
    NeoGeoCd,
    WonderSwan,
    /// Watara's Supervision, from `Roms/SUPERVISION`: `.sv` carts, and `.bin` there (a `.bin`
    /// anywhere else is a Mega Drive cart). No carts drawn.
    Supervision,
    /// Nintendo's Game & Watch units: no carts, the unit is the game.
    GameWatch,
    /// PICO-8 carts, from `Roms/PICO8` (`PICO` is Sega's Pico): `.p8.png`, a picture of the
    /// cartridge with the game in its pixels, which is also its box art, and `.p8` text carts.
    /// A `.png` that isn't a `.p8.png` is a picture, not a game. No carts drawn.
    Pico8,
    /// TIC-80 carts (`.tic`), from `Roms/TIC80`: the fantasy computer's own format. No carts
    /// drawn.
    Tic80,
    /// WASM-4 carts (`.wasm`), from `Roms/WASM4`: a game is one small WebAssembly file. No
    /// carts drawn.
    Wasm4,
    /// Arduboy games, from `Roms/ARDUBOY`: `.hex` (the program as Intel HEX) and `.arduboy` (a
    /// package of the program, its FX data and its details). No carts: a game is flashed.
    Arduboy,
    /// Arcade boards (Neo Geo, CPS and the others): each game a MAME-style set, a `.zip` or
    /// `.7z` named by the set (`mslug.zip`), named on the shelf by its emulator's list
    /// (`[games]`). No carts; a board's BIOS set (`neogeo.zip`) is no game and isn't shown.
    Arcade,
    /// PortMaster's ports, from `Roms/PORTS`: each a script started by PortMaster's runner,
    /// its name and picture from its folder (rom/ports.rs).
    Ports,
    Apps,
}

/// A tab on the shelf: either the pinned cross-console Home shelf (Recents & Favourites across
/// every system) or a single console's page.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShelfPage {
    Home,
    Console(Console),
}

impl ShelfPage {
    pub fn label(self) -> &'static str {
        match self {
            ShelfPage::Home => "Home",
            ShelfPage::Console(c) => c.label(),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ShelfPage::Home => "Home",
            ShelfPage::Console(c) => c.name(),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ShelfPage::Home => "home",
            ShelfPage::Console(c) => c.key(),
        }
    }

    pub fn from_key(key: &str) -> Option<ShelfPage> {
        if key.eq_ignore_ascii_case("home") {
            Some(ShelfPage::Home)
        } else {
            Console::from_key(key).map(ShelfPage::Console)
        }
    }

    pub fn console(self) -> Option<Console> {
        match self {
            ShelfPage::Home => None,
            ShelfPage::Console(c) => Some(c),
        }
    }

    pub fn is_home(self) -> bool {
        matches!(self, ShelfPage::Home)
    }

    /// Position in tab order (Home at 0, then consoles in `Console::PAGES` order).
    pub fn order_index(self) -> usize {
        match self {
            ShelfPage::Home => 0,
            ShelfPage::Console(c) => 1 + Console::PAGES.iter().position(|&p| p == c).unwrap_or(0),
        }
    }
}

/// The sub-sections on the cross-console Home shelf (`L2 / R2` or tapped).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HomeSection {
    #[default]
    Recent,
    Favourites,
    Rating,
    Name,
}

impl HomeSection {
    pub const ALL: [HomeSection; 4] = [
        HomeSection::Recent,
        HomeSection::Favourites,
        HomeSection::Rating,
        HomeSection::Name,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HomeSection::Recent => "Recent",
            HomeSection::Favourites => "Favourites",
            HomeSection::Rating => "Rating",
            HomeSection::Name => "Name",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            HomeSection::Recent => "recent",
            HomeSection::Favourites => "favourites",
            HomeSection::Rating => "rating",
            HomeSection::Name => "name",
        }
    }

    pub fn parse(s: &str) -> Option<HomeSection> {
        match s {
            "recent" => Some(HomeSection::Recent),
            "favourites" => Some(HomeSection::Favourites),
            "rating" => Some(HomeSection::Rating),
            "name" => Some(HomeSection::Name),
            _ => None,
        }
    }
}

impl Console {
    /// The consoles, as against the apps, in tab order.
    pub const ALL: [Console; 42] = [
        Console::Ds,
        Console::Gba,
        Console::GbaDs,
        Console::Gb,
        Console::Gbc,
        Console::Snes,
        Console::Nes,
        Console::Fds,
        Console::VirtualBoy,
        Console::PokemonMini,
        Console::N64,
        Console::MegaDrive,
        Console::MegaCd,
        Console::Sega32x,
        Console::Pico,
        Console::MasterSystem,
        Console::Sg1000,
        Console::GameGear,
        Console::Dreamcast,
        Console::PcEngine,
        Console::PcEngineCd,
        Console::SuperGrafx,
        Console::PcFx,
        Console::PlayStation,
        Console::Psp,
        Console::Atari2600,
        Console::Atari7800,
        Console::Lynx,
        Console::NeoGeoPocket,
        Console::NeoGeoCd,
        Console::WonderSwan,
        Console::Supervision,
        Console::ColecoVision,
        Console::Intellivision,
        Console::Vectrex,
        Console::GameWatch,
        Console::Pico8,
        Console::Tic80,
        Console::Wasm4,
        Console::Arduboy,
        Console::Arcade,
        Console::Ports,
    ];
    /// Every page there can be, in tab order: the consoles, then the apps.
    pub const PAGES: [Console; 43] = [
        Console::Ds,
        Console::Gba,
        Console::GbaDs,
        Console::Gb,
        Console::Gbc,
        Console::Snes,
        Console::Nes,
        Console::Fds,
        Console::VirtualBoy,
        Console::PokemonMini,
        Console::N64,
        Console::MegaDrive,
        Console::MegaCd,
        Console::Sega32x,
        Console::Pico,
        Console::MasterSystem,
        Console::Sg1000,
        Console::GameGear,
        Console::Dreamcast,
        Console::PcEngine,
        Console::PcEngineCd,
        Console::SuperGrafx,
        Console::PcFx,
        Console::PlayStation,
        Console::Psp,
        Console::Atari2600,
        Console::Atari7800,
        Console::Lynx,
        Console::NeoGeoPocket,
        Console::NeoGeoCd,
        Console::WonderSwan,
        Console::Supervision,
        Console::ColecoVision,
        Console::Intellivision,
        Console::Vectrex,
        Console::GameWatch,
        Console::Pico8,
        Console::Tic80,
        Console::Wasm4,
        Console::Arduboy,
        Console::Arcade,
        Console::Ports,
        Console::Apps,
    ];
    /// How many there are, for tables by `Console as usize`.
    pub const COUNT: usize = Self::PAGES.len();

    /// The folder under `Roms/`, as the stock OS names them; also `Saves/<folder>/`.
    pub fn folder(self) -> &'static str {
        match self {
            Console::Ds => "NDS",
            Console::Gba => "GBA",
            Console::GbaDs => "GBADS",
            Console::Gb => "GB",
            Console::Gbc => "GBC",
            Console::Snes => "SFC",
            Console::Nes => "FC",
            Console::Fds => "FDS",
            Console::VirtualBoy => "VB",
            Console::PokemonMini => "POKE",
            Console::N64 => "N64",
            Console::MegaDrive => "MD",
            Console::MegaCd => "SEGACD",
            Console::Sega32x => "32X",
            Console::Pico => "PICO",
            Console::ColecoVision => "COLECO",
            Console::Intellivision => "INTV",
            Console::Vectrex => "VECTREX",
            Console::MasterSystem => "SMS",
            Console::Sg1000 => "SG1000",
            Console::GameGear => "GG",
            Console::PcEngine => "PCE",
            Console::PcEngineCd => "PCECD",
            Console::SuperGrafx => "SGFX",
            Console::PcFx => "PCFX",
            Console::PlayStation => "PS",
            Console::Psp => "PSP",
            Console::Atari2600 => "A2600",
            Console::Atari7800 => "A7800",
            Console::Dreamcast => "DREAMCAST",
            Console::Lynx => "LYNX",
            Console::NeoGeoPocket => "NGP",
            Console::NeoGeoCd => "NEOCD",
            Console::WonderSwan => "WS",
            Console::Supervision => "SUPERVISION",
            Console::GameWatch => "GW",
            Console::Pico8 => "PICO8",
            Console::Tic80 => "TIC80",
            Console::Wasm4 => "WASM4",
            Console::Arduboy => "ARDUBOY",
            Console::Arcade => "ARCADE",
            Console::Ports => "PORTS",
            Console::Apps => "APPS",
        }
    }

    /// The folder under `Roms/` its games are in: its own, but for the GBA DS page, whose games
    /// are the Game Boy Advance's (their box art and labels with them).
    pub fn roms(self) -> &'static str {
        match self {
            Console::GbaDs => Console::Gba.folder(),
            console => console.folder(),
        }
    }

    /// Its full name, as the system picker shows it.
    pub fn name(self) -> &'static str {
        match self {
            Console::Ds => "Nintendo DS",
            Console::Gba => "Game Boy Advance",
            Console::GbaDs => "GBA DS",
            Console::Gb => "Game Boy",
            Console::Gbc => "Game Boy Color",
            Console::Snes => "Super Nintendo",
            Console::Nes => "NES / Famicom",
            Console::Fds => "Famicom Disk System",
            Console::VirtualBoy => "Virtual Boy",
            Console::PokemonMini => "Pokémon Mini",
            Console::N64 => "Nintendo 64",
            Console::MegaDrive => "Mega Drive / Genesis",
            Console::MegaCd => "Mega-CD / Sega CD",
            Console::Sega32x => "32X",
            Console::Pico => "Pico",
            Console::ColecoVision => "ColecoVision",
            Console::Intellivision => "Intellivision",
            Console::Vectrex => "Vectrex",
            Console::MasterSystem => "Master System",
            Console::Sg1000 => "SG-1000",
            Console::GameGear => "Game Gear",
            Console::PcEngine => "PC Engine",
            Console::PcEngineCd => "PC Engine CD",
            Console::SuperGrafx => "SuperGrafx",
            Console::PcFx => "PC-FX",
            Console::PlayStation => "PlayStation",
            Console::Psp => "PlayStation Portable",
            Console::Atari2600 => "Atari 2600",
            Console::Atari7800 => "Atari 7800",
            Console::Dreamcast => "Dreamcast",
            Console::Lynx => "Atari Lynx",
            Console::NeoGeoPocket => "Neo Geo Pocket",
            Console::NeoGeoCd => "Neo Geo CD",
            Console::WonderSwan => "WonderSwan",
            Console::Supervision => "Supervision",
            Console::GameWatch => "Game & Watch",
            Console::Pico8 => "PICO-8",
            Console::Tic80 => "TIC-80",
            Console::Wasm4 => "WASM-4",
            Console::Arduboy => "Arduboy",
            Console::Arcade => "Arcade",
            Console::Ports => "Ports",
            Console::Apps => "Apps",
        }
    }

    /// On the page's tab.
    pub fn label(self) -> &'static str {
        match self {
            Console::Ds => "DS",
            Console::Gba => "GBA",
            Console::GbaDs => "GBA DS",
            Console::Gb => "GB",
            Console::Gbc => "GBC",
            Console::Snes => "SNES",
            Console::Nes => "NES",
            Console::Fds => "FDS",
            Console::VirtualBoy => "VB",
            Console::PokemonMini => "PMini",
            Console::N64 => "N64",
            Console::MegaDrive => "MD",
            Console::MegaCd => "MCD",
            Console::Sega32x => "32X",
            Console::Pico => "Pico",
            Console::ColecoVision => "Coleco",
            Console::Intellivision => "INTV",
            Console::Vectrex => "Vectrex",
            Console::MasterSystem => "SMS",
            Console::Sg1000 => "SG",
            Console::GameGear => "GG",
            Console::PcEngine => "PCE",
            Console::PcEngineCd => "PCE CD",
            Console::SuperGrafx => "SGX",
            Console::PcFx => "PC-FX",
            Console::PlayStation => "PS",
            Console::Psp => "PSP",
            Console::Atari2600 => "2600",
            Console::Atari7800 => "7800",
            Console::Dreamcast => "DC",
            Console::Lynx => "Lynx",
            Console::NeoGeoPocket => "NGP",
            Console::NeoGeoCd => "NG CD",
            Console::WonderSwan => "WS",
            Console::Supervision => "SV",
            Console::GameWatch => "G&W",
            Console::Pico8 => "PICO-8",
            Console::Tic80 => "TIC-80",
            Console::Wasm4 => "WASM-4",
            Console::Arduboy => "Arduboy",
            Console::Arcade => "Arcade",
            Console::Ports => "Ports",
            Console::Apps => "Apps",
        }
    }

    /// In `settings.ini`.
    pub fn key(self) -> &'static str {
        match self {
            Console::Ds => "ds",
            Console::Gba => "gba",
            Console::GbaDs => "gbads",
            Console::Gb => "gb",
            Console::Gbc => "gbc",
            Console::Snes => "snes",
            Console::Nes => "nes",
            Console::Fds => "fds",
            Console::VirtualBoy => "virtualboy",
            Console::PokemonMini => "pokemonmini",
            Console::N64 => "n64",
            Console::MegaDrive => "megadrive",
            Console::MegaCd => "megacd",
            Console::Sega32x => "sega32x",
            Console::Pico => "pico",
            Console::ColecoVision => "colecovision",
            Console::Intellivision => "intellivision",
            Console::Vectrex => "vectrex",
            Console::MasterSystem => "mastersystem",
            Console::Sg1000 => "sg1000",
            Console::GameGear => "gamegear",
            Console::PcEngine => "pcengine",
            Console::PcEngineCd => "pcenginecd",
            Console::SuperGrafx => "supergrafx",
            Console::PcFx => "pcfx",
            Console::PlayStation => "playstation",
            Console::Psp => "psp",
            Console::Atari2600 => "atari2600",
            Console::Atari7800 => "atari7800",
            Console::Dreamcast => "dreamcast",
            Console::Lynx => "lynx",
            Console::NeoGeoPocket => "neogeopocket",
            Console::NeoGeoCd => "neogeocd",
            Console::WonderSwan => "wonderswan",
            Console::Supervision => "supervision",
            Console::GameWatch => "gamewatch",
            Console::Pico8 => "pico8",
            Console::Tic80 => "tic80",
            Console::Wasm4 => "wasm4",
            Console::Arduboy => "arduboy",
            Console::Arcade => "arcade",
            Console::Ports => "ports",
            Console::Apps => "apps",
        }
    }

    pub fn from_key(key: &str) -> Option<Console> {
        Console::PAGES.into_iter().find(|s| s.key() == key)
    }

    /// By its folder name, as emulator descriptions and launch.conf name consoles.
    pub fn from_folder(folder: &str) -> Option<Console> {
        Console::PAGES.into_iter().find(|s| s.folder() == folder)
    }

    /// The ROM file's extension (a CD game's: its cue sheet).
    pub fn ext(self) -> &'static str {
        match self {
            Console::Ds => "nds",
            Console::Gba => "gba",
            Console::GbaDs => "gba",
            Console::Gb => "gb",
            Console::Gbc => "gbc",
            Console::Snes => "sfc",
            Console::Nes => "nes",
            Console::Fds => "fds",
            Console::VirtualBoy => "vb",
            Console::PokemonMini => "min",
            Console::N64 => "z64",
            Console::MegaDrive => "md",
            Console::MegaCd => "cue",
            Console::Sega32x => "32x",
            Console::Pico => "md",
            Console::ColecoVision => "col",
            Console::Intellivision => "int",
            Console::Vectrex => "vec",
            Console::MasterSystem => "sms",
            Console::Sg1000 => "sg",
            Console::GameGear => "gg",
            Console::PcEngine => "pce",
            Console::PcEngineCd => "cue",
            Console::SuperGrafx => "sgx",
            Console::PcFx => "cue",
            Console::PlayStation => "pbp",
            Console::Psp => "iso",
            Console::Atari2600 => "a26",
            Console::Atari7800 => "a78",
            Console::Dreamcast => "gdi",
            Console::Lynx => "lnx",
            Console::NeoGeoPocket => "ngp",
            Console::NeoGeoCd => "cue",
            Console::WonderSwan => "ws",
            Console::Supervision => "sv",
            Console::GameWatch => "mgw",
            Console::Pico8 => "p8",
            Console::Tic80 => "tic",
            Console::Wasm4 => "wasm",
            Console::Arduboy => "hex",
            Console::Arcade => "zip",
            Console::Ports => "sh",
            // Apps are folders, not ROM files: never scanned for.
            Console::Apps => "",
        }
    }

    /// Whether a file with this extension (lower case) in the console's folder is one of its
    /// games: its ROM, or a zip. A Game Boy game may be either kind, in either folder: many
    /// Color games run on the first Game Boy too. A CD game is its cue sheet (the tracks it
    /// lists are not games of their own), a CHD, or a playlist of discs (.m3u, whose discs are
    /// not games of their own either), never zipped.
    fn takes(self, ext: &str) -> bool {
        self.extensions().contains(&ext)
    }

    /// The extensions its games have (lower case), as [`Console::takes`] takes them.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Console::Ds => &["nds", "zip"],
            Console::Gba | Console::GbaDs => &["gba", "zip"],
            Console::Gb | Console::Gbc => &["gb", "gbc", "zip"],
            Console::Snes => &["sfc", "smc", "zip"],
            Console::Nes => &["nes", "unf", "unif", "zip"],
            Console::Fds => &["fds", "zip"],
            Console::VirtualBoy => &["vb", "vboy", "zip"],
            Console::PokemonMini => &["min", "zip"],
            Console::N64 => &["z64", "n64", "v64", "zip"],
            Console::MegaDrive => &["md", "gen", "bin", "smd", "zip"],
            Console::MegaCd => &["cue", "chd", "m3u", "iso"],
            Console::Sega32x => &["32x", "zip"],
            Console::Pico => &["md", "bin", "zip"],
            Console::ColecoVision => &["col", "rom", "bin", "zip"],
            Console::Intellivision => &["int", "bin", "rom", "zip"],
            Console::Vectrex => &["vec", "gam", "bin", "zip"],
            Console::MasterSystem => &["sms", "zip"],
            Console::Sg1000 => &["sg", "zip"],
            Console::GameGear => &["gg", "zip"],
            Console::PcEngine => &["pce", "zip"],
            Console::PcEngineCd => &["cue", "chd", "m3u"],
            Console::SuperGrafx => &["sgx", "pce", "zip"],
            Console::PcFx => &["cue", "chd", "m3u"],
            Console::PlayStation => &["m3u", "chd", "cue", "pbp"],
            Console::Psp => &["iso", "cso", "chd", "pbp"],
            // A .bin in their folders is theirs; elsewhere it is a Mega Drive cart. A 2600
            // cart isn't played zipped (Stella refuses it).
            Console::Atari2600 => &["a26", "bin"],
            Console::Atari7800 => &["a78", "bin", "zip"],
            // A .gdi lists a GD-ROM's tracks (.bin, .raw) as a .cue lists a CD's: the tracks
            // are not games of their own. A .cdi is a whole CD.
            Console::Dreamcast => &["m3u", "chd", "gdi", "cue", "cdi"],
            Console::Lynx => &["lnx", "zip"],
            Console::NeoGeoPocket => &["ngp", "ngc", "zip"],
            Console::NeoGeoCd => &["cue", "chd"],
            Console::WonderSwan => &["ws", "wsc", "zip"],
            Console::Supervision => &["sv", "bin", "zip"],
            Console::Ports => &["sh"],
            // A unit as a MAME set, zipped or 7-Zipped, as well as converted (.mgw).
            Console::GameWatch => &["mgw", "zip", "7z"],
            // A `.png` only as `.p8.png` ([`is_p8_png`]): the scan passes other pictures over.
            Console::Pico8 => &["p8", "png", "zip"],
            Console::Tic80 => &["tic", "zip"],
            Console::Wasm4 => &["wasm", "zip"],
            // An `.arduboy` is a zip itself; the core opens it.
            Console::Arduboy => &["hex", "arduboy"],
            // A set is its archive, zipped or 7-Zipped.
            Console::Arcade => &["zip", "7z"],
            Console::Apps => &[],
        }
    }

    /// Where what its ROMs said is kept between starts, in `cache/`.
    pub fn known(self) -> &'static str {
        match self {
            Console::Ds => "games.bin",
            Console::Gba => "gba.bin",
            Console::GbaDs => "gbads.bin",
            Console::Gb => "gb.bin",
            Console::Gbc => "gbc.bin",
            Console::Snes => "snes.bin",
            Console::Nes => "nes.bin",
            Console::Fds => "fds.bin",
            Console::VirtualBoy => "virtualboy.bin",
            Console::PokemonMini => "pokemonmini.bin",
            Console::N64 => "n64.bin",
            Console::MegaDrive => "megadrive.bin",
            Console::MegaCd => "megacd.bin",
            Console::Sega32x => "sega32x.bin",
            Console::Pico => "pico.bin",
            Console::ColecoVision => "colecovision.bin",
            Console::Intellivision => "intellivision.bin",
            Console::Vectrex => "vectrex.bin",
            Console::MasterSystem => "mastersystem.bin",
            Console::Sg1000 => "sg1000.bin",
            Console::GameGear => "gamegear.bin",
            Console::PcEngine => "pcengine.bin",
            Console::PcEngineCd => "pcenginecd.bin",
            Console::SuperGrafx => "supergrafx.bin",
            Console::PcFx => "pcfx.bin",
            Console::PlayStation => "playstation.bin",
            Console::Psp => "psp.bin",
            Console::Atari2600 => "atari2600.bin",
            Console::Atari7800 => "atari7800.bin",
            Console::Dreamcast => "dreamcast.bin",
            Console::Lynx => "lynx.bin",
            Console::NeoGeoPocket => "neogeopocket.bin",
            Console::NeoGeoCd => "neogeocd.bin",
            Console::WonderSwan => "wonderswan.bin",
            Console::Supervision => "supervision.bin",
            Console::GameWatch => "gamewatch.bin",
            Console::Pico8 => "pico8.bin",
            Console::Tic80 => "tic80.bin",
            Console::Wasm4 => "wasm4.bin",
            Console::Arduboy => "arduboy.bin",
            Console::Arcade => "arcade.bin",
            Console::Ports => "ports.bin",
            Console::Apps => "apps.bin",
        }
    }

    /// The prefix of the serial printed on a cart.
    fn serial(self) -> &'static str {
        match self {
            Console::Ds => "NTR",
            Console::Gba => "AGB",
            Console::GbaDs => "AGB",
            Console::Gb => "DMG",
            Console::Gbc => "CGB",
            Console::Snes => "SNS",
            Console::Nes => "NES",
            Console::Fds => "",
            Console::VirtualBoy => "",
            Console::PokemonMini => "",
            Console::N64 => "",
            Console::MegaDrive => "",
            Console::MegaCd => "",
            Console::Sega32x => "",
            Console::Pico => "",
            Console::ColecoVision => "",
            Console::Intellivision => "",
            Console::Vectrex => "",
            Console::MasterSystem => "",
            Console::Sg1000 => "",
            Console::GameGear => "",
            Console::PcEngine => "",
            Console::PcEngineCd => "",
            Console::SuperGrafx => "",
            Console::PcFx => "",
            Console::PlayStation => "",
            Console::Psp => "",
            Console::Atari2600 => "",
            Console::Atari7800 => "",
            Console::Dreamcast => "",
            Console::Lynx => "",
            Console::NeoGeoPocket => "",
            Console::NeoGeoCd => "",
            Console::WonderSwan => "",
            Console::Supervision => "",
            Console::GameWatch => "",
            Console::Pico8 => "",
            Console::Tic80 => "",
            Console::Wasm4 => "",
            Console::Arduboy => "",
            Console::Arcade => "",
            Console::Ports => "",
            Console::Apps => "",
        }
    }
}

#[derive(Clone)]
pub struct Game {
    pub console: Console,
    pub path: PathBuf,
    pub stem: String,
    /// Four-character game code from the header, e.g. `ALTE`. Empty when unreadable.
    pub code: String,
    /// Banner title split into lines; the first is the game's name.
    pub title: Vec<String>,
    pub icon: Option<Img>,
    /// Box art kept somewhere of its own rather than in `Imgs/` beside it: an app's icon.
    pub cover: Option<PathBuf>,
    /// Its file was there when DSlot started (or came since) and is not any more. A game that
    /// goes keeps its place in the list, so that every index into it stays good while DSlot
    /// runs; the shelf doesn't show it.
    pub gone: bool,
    /// The group its emulator's list puts it in (`[games]`' last column): an arcade set's
    /// board, "Neo Geo", "CPS-2". Empty where there is none.
    pub group: String,
    /// A folder of games in the console's folder (`Roms/GB/_chromatic`), not a game: the shelf
    /// shows it among the games, and A goes into it. Its `path` is the folder, its `stem` its
    /// name, and its title's second line how many games are in it.
    pub folder: bool,
    /// The folder it is in under the console's folder, `/` between folders: `_chromatic`,
    /// `_chromatic/Hacks`; empty for one in the console's folder itself.
    pub sub: String,
}

impl Game {
    /// Whether it is started as an app (nibkit's `app.toml`) rather than by an emulator: what
    /// is on the Apps page, and on the Ports page the one that isn't a port's script,
    /// PortMaster's own tile ([`ports::get_more`]).
    pub fn is_app(&self) -> bool {
        self.console == Console::Apps
            || self.console == Console::Ports
                && !self
                    .path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("sh"))
    }

    pub fn name(&self) -> &str {
        &self.title[0]
    }

    /// `NTR-ALTE-USA` or `AGB-AWRE-USA`, as printed on a real card.
    pub fn serial(&self) -> String {
        if self.code.is_empty() {
            return String::new();
        }
        let region = match self.code.as_bytes()[3] {
            b'E' => "-USA",
            b'J' => "-JPN",
            b'P' => "-EUR",
            b'K' => "-KOR",
            b'U' => "-AUS",
            _ => "",
        };
        let prefix = if self.console == Console::Snes && self.code.ends_with('J') {
            "SHVC"
        } else {
            self.console.serial()
        };
        format!("{prefix}-{}{region}", self.code)
    }

    /// What the settings call the game: its console's folder and its ROM's name, `NDS/Golden
    /// Sun - Dark Dawn (USA)`, which tells it from a game of another console of the same name.
    pub fn key(&self) -> String {
        nibkit::settings::Scope::game_key(self.console.folder(), &self.stem)
    }

    /// `<rom dir>/<folder>/<rom name>.png`; an app's own icon for its box (`Imgs`). A game in a
    /// folder of games may have its art beside it or in the console's folder: the first there.
    pub fn art(&self, folder: &str) -> PathBuf {
        if let (Some(cover), "Imgs") = (&self.cover, folder) {
            return cover.clone();
        }
        let file = format!("{}.png", self.stem);
        let own = self.dir().join(folder).join(&file);
        let top = self.root_dir().join(folder).join(&file);
        let found = if self.sub.is_empty() || self.folder || own.is_file() || !top.is_file() {
            own
        } else {
            top
        };
        // A PICO-8 picture cart is its own box art (the PNG is the cartridge's label), unless
        // the player put a picture of their own in `Imgs/`.
        let cart = folder == "Imgs" && self.console == Console::Pico8 && !self.folder;
        if cart && is_p8_png(&self.path) && !found.is_file() {
            return self.path.clone();
        }
        found
    }

    /// The console's folder (`Roms/GB`), for a game in a folder of games as well.
    pub fn root_dir(&self) -> &Path {
        let up = if self.sub.is_empty() {
            0
        } else {
            self.sub.split('/').count()
        };
        self.dir().ancestors().nth(up).unwrap_or(self.dir())
    }

    /// The console's folder it is in (`Roms/GBA`): its file's, or, for a PSP download (an
    /// EBOOT.PBP in a folder of its own, named after it), the one that folder is in.
    pub fn dir(&self) -> &Path {
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let download = self.console == Console::Psp
            && is_eboot(&self.path)
            && dir.file_name().and_then(|n| n.to_str()) == Some(self.stem.as_str());
        match dir.parent() {
            Some(up) if download => up,
            _ => dir,
        }
    }
}

/// `known` remembers what each ROM said the last time, so that a start only lists the folders
/// and opens the ROMs it has not met. A ROM is known by its path alone: asking the card for
/// each file's size and date costs as much as reading it. Deleting the file has every ROM
/// read again.
pub fn scan(console: Console, dirs: &[PathBuf], known: &Path) -> Vec<Game> {
    let old = read_known(known).unwrap_or_default();
    if console == Console::Ds {
        crate::mark("known games read");
    }
    let mut fresh = false;
    let mut games = Vec::new();
    let mut roms = 0;
    let roots: Vec<PathBuf> = dirs
        .iter()
        .filter_map(|d| d.parent().map(Path::to_path_buf))
        .collect();
    // Each console folder, then the folders of games found in it (`sub` is where one is).
    let mut todo: Vec<(PathBuf, String)> = dirs
        .iter()
        .rev()
        .map(|d| (d.clone(), String::new()))
        .collect();
    let mut folders: Vec<(PathBuf, String, String)> = Vec::new();
    while let Some((dir, sub)) = todo.pop() {
        let dir = &dir;
        let Ok(rd) = fs::read_dir(dir) else { continue };
        // A port's name and picture are its folder's, read afresh each time (rom/ports.rs).
        let ports = if console == Console::Ports {
            ports::index(dir)
        } else {
            HashMap::new()
        };
        for entry in rd.flatten() {
            // A PSP download is a folder: its EBOOT.PBP, named after the folder.
            let (path, stem) = match download(console, &entry) {
                Some(found) => found,
                None if game_folder(console, &entry, &sub) => {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let inner = match sub.is_empty() {
                        true => name.clone(),
                        false => format!("{sub}/{name}"),
                    };
                    folders.push((entry.path(), sub.clone(), name));
                    todo.push((entry.path(), inner));
                    continue;
                }
                None => {
                    let path = entry.path();
                    let Some(stem) = rom_name(&path) else {
                        continue;
                    };
                    (path, stem)
                }
            };
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if stem.starts_with('.') || !console.takes(&ext) || plain_picture(&path) {
                continue;
            }
            // A board's BIOS set beside its games is no game of its own.
            if console == Console::Arcade && is_bios_set(&stem) {
                continue;
            }
            // A card set up for slot CFW keeps its games in Games/: one that is in Roms/ as
            // well is listed once, as the one in Roms/.
            if nibkit::paths::slot_copy(&path, &roots) {
                continue;
            }
            // A zipped DS game is listed by its file name.
            if console == Console::Ds && ext == "zip" {
                games.push(Game {
                    console,
                    path,
                    title: vec![stem.clone()],
                    stem,
                    code: String::new(),
                    icon: None,
                    cover: None,
                    gone: false,
                    group: String::new(),
                    folder: false,
                    sub: sub.clone(),
                });
                continue;
            }
            if console == Console::Ports {
                let port = entry
                    .file_name()
                    .to_str()
                    .and_then(|f| ports.get(f))
                    .cloned()
                    .unwrap_or_default();
                // On both cards: the DS card's (the later folder) only.
                games.retain(|g: &Game| g.stem != stem);
                games.push(Game {
                    console,
                    title: vec![port.title.unwrap_or_else(|| stem.clone())],
                    path,
                    stem,
                    code: String::new(),
                    icon: None,
                    cover: port.picture,
                    gone: false,
                    group: String::new(),
                    folder: false,
                    sub: sub.clone(),
                });
                continue;
            }
            roms += 1;
            let (code, title, icon) = match old.get(&path) {
                Some(k) => (k.code.clone(), k.title.clone(), k.icon.clone()),
                None => {
                    fresh = true;
                    read_header(console, &path, &stem)
                }
            };
            let title = if title.is_empty() {
                vec![stem.clone()]
            } else {
                title
            };
            games.push(Game {
                console,
                path,
                stem,
                code,
                title,
                icon,
                cover: None,
                gone: false,
                group: String::new(),
                folder: false,
                sub: sub.clone(),
            });
        }
    }
    // A playlist (.m3u) is a game of several discs: the discs it lists are not games of their
    // own.
    let listed = listed_discs(&games);
    if !listed.is_empty() {
        let before = games.len();
        games.retain(|g| !listed.contains(&g.path));
        roms -= before - games.len();
    }
    // Rewritten when a ROM was read, and when one has gone.
    if fresh || roms != old.len() {
        if let Err(e) = write_known(known, &games) {
            eprintln!("dslot: cannot write {}: {e}", known.display());
        }
    }
    // The GBA DS page: of the GBA's games (all of them kept in mind above, so that none is
    // read again), those it has a second screen for. A folder with none of them isn't shown.
    if console == Console::GbaDs {
        games.retain(|g| gbads::supported(&g.code));
    }
    games.extend(folder_entries(console, &games, folders));
    games.sort_by_key(|g| g.name().to_lowercase());
    // PortMaster itself heads the Ports page, to get more: there with no ports yet too.
    if console == Console::Ports {
        games.extend(ports::get_more());
    }
    games
}

/// The folders DSlot keeps a console's artwork in, beside its games: never folders of games.
const ART_FOLDERS: [&str; 3] = ["Imgs", "Labels", "Carts"];

/// A folder of this name, at any depth, is kept off the shelf with everything in it.
pub const HIDDEN_FOLDER: &str = "_hidden";

/// How deep folders of games go in a console's folder.
const FOLDER_DEPTH: usize = 6;

/// Whether `entry`, in the console folder's folder `sub`, is a folder that may hold games: not
/// a hidden one (`.name`, or `_hidden`), nor one of DSlot's artwork, nor on the Ports page (a port's folder is its
/// data) or the Apps page.
fn game_folder(console: Console, entry: &fs::DirEntry, sub: &str) -> bool {
    let name = entry.file_name();
    let Some(name) = name.to_str() else {
        return false;
    };
    !matches!(console, Console::Ports | Console::Apps)
        && !name.starts_with('.')
        && !name.eq_ignore_ascii_case(HIDDEN_FOLDER)
        && !ART_FOLDERS.iter().any(|a| name.eq_ignore_ascii_case(a))
        && (sub.is_empty() || sub.split('/').count() < FOLDER_DEPTH)
        && entry.file_type().is_ok_and(|t| t.is_dir())
}

/// The folders of games among `folders` (each its path, the folder it is in and its name), as
/// entries for the shelf: those with games in them (or in folders in them), the one of a name
/// on each card listed once.
fn folder_entries(
    console: Console,
    games: &[Game],
    folders: Vec<(PathBuf, String, String)>,
) -> Vec<Game> {
    let mut entries: Vec<Game> = Vec::new();
    for (path, sub, name) in folders {
        let inner = match sub.is_empty() {
            true => name.clone(),
            false => format!("{sub}/{name}"),
        };
        if entries.iter().any(|e| e.sub == sub && e.stem == name) {
            continue;
        }
        let n = games
            .iter()
            .filter(|g| g.sub == inner || g.sub.starts_with(&format!("{inner}/")))
            .count();
        if n == 0 {
            continue;
        }
        entries.push(Game {
            console,
            path,
            title: vec![
                name.clone(),
                format!("{n} {}", if n == 1 { "game" } else { "games" }),
            ],
            stem: name,
            code: String::new(),
            icon: None,
            cover: None,
            gone: false,
            group: String::new(),
            folder: true,
            sub,
        });
    }
    entries
}

/// A folder of games' name as the shelf shows it: without the `_`s it starts with where
/// `hide_underscore` (`_chromatic` is `chromatic`), unless that leaves nothing.
pub fn folder_name(stem: &str, hide_underscore: bool) -> &str {
    match stem.trim_start_matches('_') {
        rest if hide_underscore && !rest.is_empty() => rest,
        _ => stem,
    }
}

/// Names the folders of games among `games` as the shelf shows them ([`folder_name`]).
/// Returns those whose name changed.
pub fn name_folders(games: &mut [Game], hide_underscore: bool) -> Vec<usize> {
    let mut changed = Vec::new();
    for (i, g) in games.iter_mut().enumerate().filter(|(_, g)| g.folder) {
        let name = folder_name(&g.stem, hide_underscore);
        if g.title[0] != name {
            g.title[0] = name.to_owned();
            changed.push(i);
        }
    }
    changed
}

/// Up to `most` of the games in the folder of games `folder`, by name, for its picture: those
/// right in it first, then those in the folders in it. Each knows its place, so its art is
/// found as the shelf finds it.
pub fn folder_samples(folder: &Game, most: usize) -> Vec<Game> {
    let inner = match folder.sub.is_empty() {
        true => folder.stem.clone(),
        false => format!("{}/{}", folder.sub, folder.stem),
    };
    let mut found = Vec::new();
    let mut todo = vec![(folder.path.clone(), inner)];
    while let Some((dir, sub)) = todo.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        let mut entries: Vec<fs::DirEntry> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name().to_ascii_lowercase());
        let mut deeper = Vec::new();
        for entry in entries {
            if found.len() >= most {
                return found;
            }
            if game_folder(folder.console, &entry, &sub) {
                let name = entry.file_name().to_string_lossy().into_owned();
                deeper.push((entry.path(), format!("{sub}/{name}")));
                continue;
            }
            let path = entry.path();
            let Some(stem) = rom_name(&path) else {
                continue;
            };
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if stem.starts_with('.')
                || !folder.console.takes(&ext)
                || plain_picture(&path)
                || !path.is_file()
            {
                continue;
            }
            let (code, title, icon) = match folder.console == Console::Ds && ext == "zip" {
                true => (String::new(), Vec::new(), None),
                false => read_header(folder.console, &path, &stem),
            };
            found.push(Game {
                console: folder.console,
                path,
                title: if title.is_empty() {
                    vec![stem.clone()]
                } else {
                    title
                },
                stem,
                code,
                icon,
                cover: None,
                gone: false,
                group: String::new(),
                folder: false,
                sub: sub.clone(),
            });
        }
        // The folders in it after its own games, the first of them first.
        todo.extend(deeper.into_iter().rev());
    }
    found
}

/// The arcade BIOS sets FinalBurn Neo names (its libretro README's "BIOS" tables): there for the
/// boards' games, never games of their own.
const BIOS_SETS: [&str; 14] = [
    "atarisy1", "bubsys", "cchip", "decocass", "isgsm", "midssio", "namcoc69", "namcoc70",
    "namcoc75", "neogeo", "nmk004", "pgm", "skns", "ym2608",
];

fn is_bios_set(stem: &str) -> bool {
    BIOS_SETS.iter().any(|b| stem.eq_ignore_ascii_case(b))
}

/// A PSP game downloaded from the PlayStation Store: a folder in `Roms/PSP` holding its
/// EBOOT.PBP (`Roms/PSP/<Name>/EBOOT.PBP`). The game is the EBOOT.PBP, its name the folder's.
/// None for anything else, and for a folder with no EBOOT.PBP in it (`Imgs/`, say).
fn download(console: Console, entry: &fs::DirEntry) -> Option<(PathBuf, String)> {
    if console != Console::Psp || !entry.file_type().ok()?.is_dir() {
        return None;
    }
    let eboot = fs::read_dir(entry.path())
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| is_eboot(p) && p.is_file())?;
    Some((eboot, entry.file_name().to_str()?.to_owned()))
}

/// Whether `path` is named EBOOT.PBP, in any case.
fn is_eboot(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("EBOOT.PBP"))
}

/// The discs the playlists among `games` list (an .m3u lists a game's discs, one file to a
/// line, beside it; `#` lines are comments).
fn listed_discs(games: &[Game]) -> std::collections::HashSet<PathBuf> {
    games
        .iter()
        .filter(|g| {
            g.path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("m3u"))
        })
        .filter_map(|g| {
            Some((
                g.path.parent()?.to_owned(),
                fs::read_to_string(&g.path).ok()?,
            ))
        })
        .flat_map(|(dir, list)| {
            list.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(|l| dir.join(l))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Names the games an emulator lists (its `[games]` file: a MAME set by its name, say) as it
/// lists them: the title, and under it the model, year and series it gives.
pub fn name_from_lists(games: &mut [Game], emulators: &crate::emulator::Emulators) {
    for g in games.iter_mut() {
        if let Some(u) = emulators.unit(g.console.folder(), &g.stem) {
            let about: Vec<&str> = [u.model.as_str(), u.year.as_str(), u.series.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect();
            g.title = std::iter::once(u.title.clone())
                .chain((!about.is_empty()).then(|| about.join("  \u{b7}  ")))
                .collect();
            g.group = u.series.clone();
        }
    }
}

/// The apps found in `Roms/APPS`, as games on the Apps page: an app's folder (or the stock
/// menu's script) is its path, its folder's name its stem, its description the line under its
/// name, its icon its box.
pub fn apps(found: &[nibkit::dslot::Found]) -> Vec<Game> {
    let game = |f: &nibkit::dslot::Found| {
        let path = app_path(f);
        let title = std::iter::once(f.app.shown_name().to_owned())
            .chain(f.app.shown_description().map(str::to_owned))
            .collect();
        Game {
            console: Console::Apps,
            path,
            stem: f.id.clone(),
            code: String::new(),
            title,
            icon: None,
            cover: f.icon.clone(),
            gone: false,
            group: String::new(),
            folder: false,
            sub: String::new(),
        }
    };
    found.iter().map(game).collect()
}

/// What an app is known by on the shelf (its play time, favourite and rating): its folder, or
/// the stock menu's script it is.
pub fn app_path(f: &nibkit::dslot::Found) -> PathBuf {
    match f.app.command.as_slice() {
        [bash, script] if bash == "/bin/bash" => PathBuf::from(script),
        _ => f.folder.clone(),
    }
}

/// What a ROM says about itself: its game code, its title lines and its icon.
fn read_header(console: Console, path: &Path, stem: &str) -> (String, Vec<String>, Option<Img>) {
    match console {
        Console::Ds => parse(path).unwrap_or_default(),
        Console::Gba | Console::GbaDs => parse_gba(path, stem),
        Console::Gb | Console::Gbc => parse_gb(path, stem),
        Console::Snes => snes::parse(path, stem),
        // NES cartridge dumps have no universal title/publisher/serial fields. Keep the
        // filename, including for NES 2.0 and UNIF, instead of inventing cartridge metadata.
        // A Game & Watch file (.mgw, a converted unit) has no header either, and the newer
        // systems' names come from their files too.
        Console::Nes
        | Console::MegaDrive
        | Console::MegaCd
        | Console::Sega32x
        | Console::ColecoVision
        | Console::Intellivision
        | Console::Vectrex
        | Console::Pico
        | Console::GameGear
        | Console::Atari2600
        | Console::Atari7800
        | Console::Lynx
        | Console::GameWatch
        | Console::Fds
        | Console::N64
        | Console::MasterSystem
        | Console::Sg1000
        | Console::PcEngine
        | Console::PcEngineCd
        | Console::SuperGrafx
        | Console::PcFx
        | Console::PlayStation
        | Console::Psp
        | Console::Dreamcast
        | Console::NeoGeoPocket
        | Console::WonderSwan
        | Console::VirtualBoy
        | Console::PokemonMini
        | Console::Supervision
        | Console::NeoGeoCd
        | Console::Pico8
        | Console::Tic80
        | Console::Wasm4
        | Console::Arduboy => (String::new(), vec![tidy(stem)], None),
        // A set's name says little (`mslug`): its emulator's list names it (`name_from_lists`).
        Console::Arcade => (String::new(), vec![stem.to_owned()], None),
        // An app says nothing about itself in a header: its app.toml has been read, and a
        // port's folder (`scan`).
        Console::Apps | Console::Ports => (String::new(), vec![stem.to_owned()], None),
    }
}

/// One ROM file as a game, outside a scan (`dslot --launch`). Its console is its folder's
/// (`Roms/GBA/...`), or else its extension's; a .zip outside a console's folder is a DS game.
pub fn read_one(path: &Path) -> Option<Game> {
    // A PSP download, `Roms/PSP/<Name>/EBOOT.PBP`: the game is named after its folder.
    let up = path.parent()?;
    let download = is_eboot(path)
        && up.parent().and_then(Path::file_name) == Some(Console::Psp.folder().as_ref());
    if download {
        let stem = up.file_name()?.to_str()?.to_owned();
        return Some(Game {
            console: Console::Psp,
            path: path.to_owned(),
            title: vec![tidy(&stem)],
            stem,
            code: String::new(),
            icon: None,
            cover: None,
            gone: false,
            group: String::new(),
            folder: false,
            sub: String::new(),
        });
    }
    let folder = up.file_name()?.to_str()?;
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    // A zip by the extension under it: `Tetris DX (World).gbc.zip`.
    let inner = (ext == "zip")
        .then(|| Path::new(path.file_stem()?).extension()?.to_str())
        .flatten()
        .map(str::to_ascii_lowercase);
    let rom_ext = inner.as_deref().unwrap_or(&ext);
    // An arcade set is known by its folder alone: a zip says nothing of its board. So are a
    // Mega-CD disc (a .cue or .chd is the PC Engine CD's elsewhere, as it was before) and a
    // Pico cart (a Mega Drive dump), and a PC-FX or Neo Geo CD disc. (A SuperGrafx card is
    // known by its .sgx too; a .pce elsewhere stays the PC Engine's.)
    let by_ext = Console::ALL
        .into_iter()
        .filter(|c| {
            !matches!(
                c,
                Console::Arcade
                    | Console::MegaCd
                    | Console::Pico
                    | Console::PcFx
                    | Console::NeoGeoCd
            )
        })
        .find(|c| {
            c.ext() == rom_ext
                || (*c == Console::Snes && rom_ext == "smc")
                || (*c == Console::Nes && matches!(rom_ext, "unf" | "unif"))
                || (*c == Console::N64 && matches!(rom_ext, "n64" | "v64"))
                || (*c == Console::MegaDrive && matches!(rom_ext, "gen" | "bin" | "smd"))
                || (*c == Console::NeoGeoPocket && rom_ext == "ngc")
                || (*c == Console::WonderSwan && rom_ext == "wsc")
                || (*c == Console::VirtualBoy && rom_ext == "vboy")
                || (*c == Console::PcEngineCd && rom_ext == "chd")
                || (*c == Console::Psp && rom_ext == "cso")
                || (*c == Console::Dreamcast && rom_ext == "cdi")
                || (*c == Console::Arduboy && rom_ext == "arduboy")
        });
    // A PICO-8 picture cart says `png`: its two extensions together name it.
    let console = Console::from_folder(folder)
        .or(is_p8_png(path).then_some(Console::Pico8))
        .or(by_ext)
        .unwrap_or(Console::Ds);
    let stem = rom_name(path)?;
    let zipped_ds = console == Console::Ds && ext == "zip";
    let (code, title, icon) = if zipped_ds {
        Default::default()
    } else {
        read_header(console, path, &stem)
    };
    let title = if title.is_empty() {
        vec![stem.clone()]
    } else {
        title
    };
    Some(Game {
        console,
        path: path.to_owned(),
        stem,
        code,
        title,
        icon,
        cover: None,
        gone: false,
        group: String::new(),
        folder: false,
        sub: String::new(),
    })
}

/// Whether `path` is a PICO-8 cart saved as a picture, `<name>.p8.png`: the cartridge's label
/// as a PNG, the game in the low bits of its pixels. Any case.
pub fn is_p8_png(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.len() > 7 && n.to_ascii_lowercase().ends_with(".p8.png"))
}

/// A `.png` that is no PICO-8 cart: box art or a screenshot left among the carts, never a game.
fn plain_picture(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        && !is_p8_png(path)
}

/// A ROM's name: its file's without the extension, and without the ROM's own extension under a
/// zip's (`Tetris DX (World).gbc.zip` is `Tetris DX (World)`); a PICO-8 picture cart's without
/// both of its (`Celeste.p8.png` is `Celeste`, as `Celeste.p8` is, and as nibcase names it).
/// Its artwork and saves go by it.
pub fn rom_name(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    if is_p8_png(path) {
        return Some(stem[..stem.len() - ".p8".len()].to_owned());
    }
    let zipped = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if zipped && is_p8_png(Path::new(stem)) {
        return Some(stem[..stem.len() - ".p8.png".len()].to_owned());
    }
    let inner = Path::new(stem).extension().and_then(|e| e.to_str());
    // `png` is a cart's only after `.p8`, which is dealt with above.
    let rom_ext = |e: &str| {
        Console::ALL.into_iter().any(|c| {
            e != "zip" && !e.eq_ignore_ascii_case("png") && c.takes(&e.to_ascii_lowercase())
        })
    };
    Some(match inner {
        Some(e) if zipped && rom_ext(e) => stem[..stem.len() - e.len() - 1].to_owned(),
        _ => stem.to_owned(),
    })
}

/// One ROM as the last scan found it.
struct Known {
    code: String,
    title: Vec<String>,
    icon: Option<Img>,
}

const KNOWN_MAGIC: &[u8] = b"dslot games 2\n";

fn write_known(file: &Path, games: &[Game]) -> std::io::Result<()> {
    let text = |out: &mut Vec<u8>, s: &str| {
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    };
    let mut out = KNOWN_MAGIC.to_vec();
    // Everything but a zipped DS game, which is listed by its name alone.
    let read = |g: &&Game| {
        g.console != Console::Ds
            || g.path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("nds"))
    };
    for g in games.iter().filter(read) {
        text(&mut out, &g.path.to_string_lossy());
        text(&mut out, &g.code);
        text(&mut out, &g.title.join("\n"));
        match &g.icon {
            Some(icon) if icon.px.len() == 32 * 32 * 4 => {
                out.push(1);
                out.extend(&icon.px);
            }
            _ => out.push(0),
        }
    }
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file, out)
}

/// `None` for a missing, older or damaged file: everything is then read from the ROMs again.
fn read_known(file: &Path) -> Option<HashMap<PathBuf, Known>> {
    let bytes = fs::read(file).ok()?;
    let mut rest = bytes.strip_prefix(KNOWN_MAGIC)?;
    fn take<'a>(rest: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        if rest.len() < n {
            return None;
        }
        let (head, tail) = rest.split_at(n);
        *rest = tail;
        Some(head)
    }
    fn text(rest: &mut &[u8]) -> Option<String> {
        let n = u32::from_le_bytes(take(rest, 4)?.try_into().ok()?) as usize;
        String::from_utf8(take(rest, n)?.to_vec()).ok()
    }
    let mut known = HashMap::new();
    while !rest.is_empty() {
        let path = PathBuf::from(text(&mut rest)?);
        let code = text(&mut rest)?;
        let title = text(&mut rest)?.lines().map(str::to_owned).collect();
        let icon = match take(&mut rest, 1)?[0] {
            0 => None,
            _ => Some(Img {
                w: 32,
                h: 32,
                px: take(&mut rest, 32 * 32 * 4)?.to_vec(),
            }),
        };
        known.insert(path, Known { code, title, icon });
    }
    Some(known)
}

const BANNER_LEN: usize = 0x840;
const ICON_BITMAP: usize = 0x20;
const ICON_PALETTE: usize = 0x220;
const TITLE_ENGLISH: usize = 0x340;

fn parse(path: &Path) -> Option<(String, Vec<String>, Option<Img>)> {
    let mut f = File::open(path).ok()?;
    let mut head = [0u8; 0x70];
    f.read_exact(&mut head).ok()?;
    let code: String = head[0x0C..0x10].iter().map(|&b| b as char).collect();
    let code = if code.chars().all(|c| c.is_ascii_alphanumeric()) {
        code
    } else {
        String::new()
    };

    let offset = u32::from_le_bytes(head[0x68..0x6C].try_into().ok()?);
    let mut banner = [0u8; BANNER_LEN];
    if offset == 0
        || f.seek(SeekFrom::Start(offset as u64)).is_err()
        || f.read_exact(&mut banner).is_err()
    {
        return Some((code, Vec::new(), None));
    }

    let units: Vec<u16> = banner[TITLE_ENGLISH..TITLE_ENGLISH + 0x100]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&u| u != 0)
        .collect();
    let title: Vec<String> = String::from_utf16_lossy(&units)
        .lines()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();

    Some((code, title, Some(decode_icon(&banner))))
}

/// 4x4 tiles of 8x8 pixels, 4 bits each, low nibble first. Palette entry 0 is transparent.
fn decode_icon(banner: &[u8]) -> Img {
    let mut pal = [[0u8; 4]; 16];
    for (i, p) in pal.iter_mut().enumerate().skip(1) {
        let c = u16::from_le_bytes([
            banner[ICON_PALETTE + i * 2],
            banner[ICON_PALETTE + i * 2 + 1],
        ]);
        let up = |v: u16| ((v & 31) as u8) << 3 | ((v & 31) as u8) >> 2;
        *p = [up(c), up(c >> 5), up(c >> 10), 255];
    }
    let mut img = Img::new(32, 32);
    for tile in 0..16 {
        for row in 0..8 {
            for col in 0..8 {
                let byte = banner[ICON_BITMAP + tile * 32 + row * 4 + col / 2];
                let idx = if col % 2 == 0 { byte & 15 } else { byte >> 4 } as usize;
                let (x, y) = ((tile % 4) * 8 + col, (tile / 4) * 8 + row);
                img.px[(y * 32 + x) * 4..][..4].copy_from_slice(&pal[idx]);
            }
        }
    }
    img
}

/// A GBA game: its name from the file (No-Intro names, less what is in brackets), with the
/// maker under it, and the game code from the cartridge header at 0xA0: a 12-character title,
/// the 4-character code and the 2-character maker. A zip is read up to the header of its first
/// file, which is all that has to come off the card.
fn parse_gba(path: &Path, stem: &str) -> (String, Vec<String>, Option<Img>) {
    let mut title = vec![tidy(stem)];
    let Some(head) = rom_head(path, 0xC0) else {
        return (String::new(), title, None);
    };
    let text = |r: std::ops::Range<usize>| -> String {
        head[r]
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as char)
            .collect()
    };
    let code = text(0xAC..0xB0);
    let code = if code.len() == 4 && code.chars().all(|c| c.is_ascii_alphanumeric()) {
        code
    } else {
        String::new()
    };
    if let Some(maker) = maker(&text(0xB0..0xB2)) {
        title.push(maker.to_owned());
    }
    if title[0].is_empty() {
        title[0] = text(0xA0..0xAC).trim().to_owned();
    }
    (code, title, None)
}

/// A GB or GBC game: as for GBA, the name from the file and the maker from the header, at
/// 0x100: the title from 0x134 (16 characters, or 11 and a 4-character game code before the CGB
/// flag at 0x143 on later carts), the licensee at 0x14B (or 0x144 when that says 0x33).
fn parse_gb(path: &Path, stem: &str) -> (String, Vec<String>, Option<Img>) {
    let mut title = vec![tidy(stem)];
    let Some(head) = rom_head(path, 0x150) else {
        return (String::new(), title, None);
    };
    let text = |r: std::ops::Range<usize>| -> String {
        head[r]
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as char)
            .collect()
    };
    let cgb = head[0x143] & 0x80 != 0;
    let code = text(0x13F..0x143);
    let code = if cgb
        && code.len() == 4
        && code
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        code
    } else {
        String::new()
    };
    let licensee = match head[0x14B] {
        0x33 => text(0x144..0x146),
        old => format!("{old:02X}"),
    };
    if let Some(maker) = maker(&licensee) {
        title.push(maker.to_owned());
    }
    if title[0].is_empty() {
        title[0] = text(0x134..if code.is_empty() { 0x143 } else { 0x13F })
            .trim()
            .to_owned();
    }
    (code, title, None)
}

/// The first `len` bytes of the ROM, from the file or from the first file in a zip.
fn rom_head(path: &Path, len: usize) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    let zipped = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if !zipped {
        let mut head = vec![0u8; len];
        f.read_exact(&mut head).ok()?;
        return Some(head);
    }
    // The local file header: signature, then method at 8, name and extra lengths at 26 and 28.
    let mut local = [0u8; 30];
    f.read_exact(&mut local).ok()?;
    if local[..4] != *b"PK\x03\x04" {
        return None;
    }
    let le16 = |at: usize| u16::from_le_bytes([local[at], local[at + 1]]) as u64;
    let (method, skip) = (le16(8), le16(26) + le16(28));
    f.seek(SeekFrom::Current(skip as i64)).ok()?;
    // Deflate reaches a header's worth of output well inside its first few kilobytes.
    let mut packed = vec![0u8; 16 * 1024];
    let n = f.read(&mut packed).ok()?;
    packed.truncate(n);
    let head = match method {
        0 => packed,
        8 => inflate_head(&packed, len)?,
        _ => return None,
    };
    (head.len() >= len).then(|| head[..len].to_vec())
}

/// The first `want` bytes a raw deflate stream inflates to, from as much of it as is given.
fn inflate_head(packed: &[u8], want: usize) -> Option<Vec<u8>> {
    use miniz_oxide::inflate::core::{decompress, inflate_flags, DecompressorOxide};
    let mut state = DecompressorOxide::new();
    let mut out = vec![0u8; 64 * 1024];
    let (_, _, made) = decompress(
        &mut state,
        packed,
        &mut out,
        0,
        inflate_flags::TINFL_FLAG_HAS_MORE_INPUT,
    );
    (made >= want).then(|| out[..want].to_vec())
}

/// "Advance Wars 2 - Black Hole Rising (USA)" is shown as "Advance Wars 2 - Black Hole Rising",
/// "Legend of Zelda, The - A Link to the Past (USA)" as "The Legend of Zelda - A Link to the Past".
fn tidy(stem: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in stem.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() {
        return stem.to_owned();
    }
    // No-Intro puts the article last: "King of Fighters EX, The - NeoBlood".
    let (head, tail) = out
        .split_once(" - ")
        .map_or((out.as_str(), ""), |(h, t)| (h, t));
    for article in ["The", "A", "An"] {
        if let Some(name) = head.strip_suffix(&format!(", {article}")) {
            let name = format!("{article} {name}");
            return if tail.is_empty() {
                name
            } else {
                format!("{name} - {tail}")
            };
        }
    }
    out
}

/// The publisher, by the two-character licensee code in a GBA header. The common ones only.
fn maker(code: &str) -> Option<&'static str> {
    Some(match code {
        "01" => "Nintendo",
        "08" => "Capcom",
        "13" => "Electronic Arts",
        "18" => "Hudson Soft",
        "20" => "Destination Software",
        "41" => "Ubisoft",
        "4F" => "Eidos",
        "4Q" => "Disney",
        "51" => "Acclaim",
        "52" => "Activision",
        "54" => "Take-Two",
        "5D" => "Midway",
        "5G" => "Majesco",
        "64" => "LucasArts",
        "69" => "Electronic Arts",
        "6S" => "TDK Mediactive",
        "70" => "Atari",
        "78" => "THQ",
        "7D" => "Vivendi",
        "7G" => "Jester Interactive",
        "8P" => "Sega",
        "A4" => "Konami",
        "AF" => "Namco",
        "B2" => "Bandai",
        "E9" => "Natsume",
        "EB" => "Atlus",
        "GD" => "Square Enix",
        "GT" => "505 Games",
        "HY" => "Sachen",
        "KM" => "Deep Silver",
        _ => return None,
    })
}

/// Mean colour of the icon's opaque pixels; the base for generated labels and boxes.
pub fn icon_colour(icon: &Img) -> [u8; 3] {
    let mut acc = [0u32; 3];
    let mut n = 0u32;
    for p in icon.px.chunks_exact(4).filter(|p| p[3] > 0) {
        for k in 0..3 {
            acc[k] += p[k] as u32;
        }
        n += 1;
    }
    if n == 0 {
        return [70, 80, 100];
    }
    [(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8]
}

/// Writes a Roms folder of tiny fake games (headers and DS banners only),
/// so the shelf can be tried without any.
pub fn make_demo(roms: &Path) -> std::io::Result<()> {
    const DEMO: [(&str, &str, &str, [&str; 8]); 6] = [
        (
            "Lantern Tide",
            "ALTE",
            "Harbor Works",
            [
                "..kkkk..", ".kyyyyk.", "kywyyyok", "kyyyyyok", "kyyyyook", ".koooyk.", "..kkkk..",
                "...kk...",
            ],
        ),
        (
            "Mole Patrol",
            "AMPE",
            "Burrow Soft",
            [
                "........", "..nnnn..", ".nnnnnn.", "nkwnnwkn", "nnnrrnnn", ".nnnnnn.", "..n..n..",
                "........",
            ],
        ),
        (
            "Kite & Compass",
            "AKCP",
            "Northwind",
            [
                "...r....", "..rrr...", ".rrwrr..", "rrwwwrr.", ".rrwrr..", "..rrr.k.", "...r...k",
                "......k.",
            ],
        ),
        (
            "Sunday Circuit",
            "ASCE",
            "Pitlane",
            [
                "........", "..rrrr..", ".rbbbbr.", "rrrrrrrr", "rwrrrrwr", "kkrrrrkk", "kk....kk",
                "........",
            ],
        ),
        (
            "Paper Harbor",
            "APHJ",
            "Foldworks",
            [
                "...k....", "...kw...", "...kww..", "...kwww.", "...k....", "nnnnnnnn", ".nnnnnn.",
                "bbbbbbbb",
            ],
        ),
        (
            "Vole Opera",
            "AVOE",
            "Burrow Soft",
            [
                "gggggggg", "g.g..g.g", "gggggggg", "..gyyg..", ".gyyyyg.", ".gywwyg.", ".gyyyyg.",
                "..gggg..",
            ],
        ),
    ];
    const PALETTE: [(char, [u8; 3]); 9] = [
        ('y', [255, 210, 122]),
        ('o', [232, 137, 47]),
        ('w', [255, 244, 214]),
        ('k', [16, 19, 26]),
        ('b', [121, 200, 228]),
        ('r', [226, 59, 59]),
        ('g', [123, 191, 106]),
        ('n', [138, 86, 40]),
        ('.', [0, 0, 0]),
    ];
    let dir = roms.join(Console::Ds.folder());
    fs::create_dir_all(&dir)?;
    for (name, code, maker, art) in DEMO {
        let mut rom = vec![0u8; 0x200 + BANNER_LEN];
        rom[..name.len().min(12)]
            .copy_from_slice(&name.to_ascii_uppercase().as_bytes()[..name.len().min(12)]);
        rom[0x0C..0x10].copy_from_slice(code.as_bytes());
        rom[0x68..0x6C].copy_from_slice(&0x200u32.to_le_bytes());
        let b = &mut rom[0x200..];
        b[0] = 1;
        for (i, (_, c)) in PALETTE.iter().enumerate().take(8) {
            let v = (c[0] as u16 >> 3) | (c[1] as u16 >> 3) << 5 | (c[2] as u16 >> 3) << 10;
            b[ICON_PALETTE + (i + 1) * 2..][..2].copy_from_slice(&v.to_le_bytes());
        }
        for y in 0..32 {
            for x in 0..32 {
                let ch = art[y / 4].as_bytes()[x / 4] as char;
                let idx = PALETTE
                    .iter()
                    .position(|(p, _)| *p == ch)
                    .map(|i| (i + 1) % 9)
                    .unwrap_or(0) as u8;
                let (tile, row, col) = ((y / 8) * 4 + x / 8, y % 8, x % 8);
                b[ICON_BITMAP + tile * 32 + row * 4 + col / 2] |=
                    if col % 2 == 0 { idx } else { idx << 4 };
            }
        }
        let text = format!("{name}\n{maker}");
        for lang in 0..6 {
            for (i, u) in text.encode_utf16().enumerate() {
                b[0x240 + lang * 0x100 + i * 2..][..2].copy_from_slice(&u.to_le_bytes());
            }
        }
        fs::write(dir.join(format!("{name}.nds")), rom)?;
    }
    let gba = roms.join(Console::Gba.folder());
    fs::create_dir_all(&gba)?;
    for (name, code, maker) in [
        ("Tidepool Racer (USA)", "ATRE", "78"),
        ("Moth & Lamp (Europe)", "AMLP", "01"),
        ("Signal Hill (Japan)", "ASHJ", "A4"),
    ] {
        let mut rom = vec![0u8; 0xC0];
        let short = name.to_ascii_uppercase();
        let short = &short.as_bytes()[..12];
        rom[0xA0..0xAC].copy_from_slice(short);
        rom[0xAC..0xB0].copy_from_slice(code.as_bytes());
        rom[0xB0..0xB2].copy_from_slice(maker.as_bytes());
        rom[0xB2] = 0x96;
        fs::write(gba.join(format!("{name}.gba")), rom)?;
    }
    // Game Boy games, original and Color-only: a header with a title, and a code on the
    // Color one.
    for (console, name, code) in [
        (Console::Gb, "Pebble Garden (World)", ""),
        (Console::Gb, "Lighthouse Keeper (USA, Europe)", ""),
        (Console::Gbc, "Firefly Market (USA)", "AFME"),
        (Console::Gbc, "Copper Comet (Europe)", "ACCP"),
    ] {
        let dir = roms.join(console.folder());
        fs::create_dir_all(&dir)?;
        let mut rom = vec![0u8; 0x150];
        let title = name.to_ascii_uppercase();
        let title = &title.as_bytes()[..11];
        rom[0x134..0x13F].copy_from_slice(title);
        if !code.is_empty() {
            rom[0x13F..0x143].copy_from_slice(code.as_bytes());
            rom[0x143] = 0xC0;
        }
        rom[0x14B] = 0x01;
        fs::write(dir.join(format!("{name}.{}", console.ext())), rom)?;
    }
    // SNES games: fabricated LoROM headers, not executable ROMs.
    let snes = roms.join(Console::Snes.folder());
    fs::create_dir_all(&snes)?;
    for (name, code) in [
        ("Moon Bay (USA)", "AMBE"),
        ("Cloud Orchard (Japan)", "ACOJ"),
    ] {
        let mut rom = vec![0u8; 0x8000];
        let head = &mut rom[0x7FB0..];
        head[..2].copy_from_slice(b"01");
        head[2..6].copy_from_slice(code.as_bytes());
        head[0x10..0x25].fill(b' ');
        head[0x10..0x18].copy_from_slice(b"DEMO ROM");
        head[0x25] = 0x20;
        head[0x2A] = 0x33;
        head[0x2C..0x30].copy_from_slice(&[0xCB, 0xED, 0x34, 0x12]);
        head[0x4C..0x4E].copy_from_slice(&0x8000u16.to_le_bytes());
        fs::write(snes.join(format!("{name}.sfc")), rom)?;
    }
    // A fabricated iNES cartridge header for the NES shelf preview; not a playable game.
    let nes = roms.join(Console::Nes.folder());
    fs::create_dir_all(&nes)?;
    for name in ["Star Lantern (World)", "Paper Harbor (USA)"] {
        let mut rom = vec![0; 16];
        rom[..4].copy_from_slice(b"NES\x1a");
        rom[4] = 1;
        rom[5] = 1;
        fs::write(nes.join(format!("{name}.nes")), rom)?;
    }
    // Named placeholders for shelf previews; no executable game data.
    for (console, names) in [
        (
            Console::MegaDrive,
            ["Copper Coast (World)", "Harbour Run (USA)"],
        ),
        (
            Console::GameGear,
            ["Pocket Orchard (World)", "Lantern Ferry (Europe)"],
        ),
        (Console::Lynx, ["Amber Trail (World)", "Night Glider (USA)"]),
    ] {
        let folder = roms.join(console.folder());
        fs::create_dir_all(&folder)?;
        for name in names {
            fs::write(
                folder.join(format!("{name}.{}", console.ext())),
                b"DSlot preview",
            )?;
        }
    }
    // An app, with an icon: a folder in APPS (nibkit::dslot::apps).
    let app = roms.join("APPS/Tide Clock");
    fs::create_dir_all(&app)?;
    let toml = "name = \"Tide Clock\"\ndescription = \"A demo app\"\ncommand = [\"sleep\", \"1\"]\nruns_on = [\"nibos\", \"stock\", \"desktop\"]\n";
    fs::write(app.join("app.toml"), toml)?;
    let mut icon = Img::new(64, 64);
    icon.rrect(0.0, 0.0, 64.0, 64.0, [12.0; 4], [40, 120, 150, 255]);
    icon.rrect(18.0, 18.0, 28.0, 28.0, [14.0; 4], [255, 210, 122, 255]);
    crate::gfx::save_png(&app.join("icon.png"), 64, 64, &icon.px).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn names(games: &[Game]) -> Vec<&str> {
        games.iter().map(|g| g.name()).collect()
    }

    /// Two cards, one laid out as the stock OS does (`Roms/`), the other set up for slot CFW
    /// (`Games/`): both are read, and a game in both is listed once, as the one in `Roms/`.
    #[test]
    fn slot_card_layout() {
        let dir = TempDir::new("slot-layout");
        let put = |path: &str| {
            let p = dir.path().join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"fixture").unwrap();
            p
        };
        put("one/Roms/GB/Tetris (World).gb");
        put("two/Games/GB/Tetris (World).gb");
        put("two/Games/GB/Kirby's Dream Land (USA, Europe).gb");
        put("one/Games/GB/Link's Awakening.gb");
        let dirs: Vec<PathBuf> = ["one/Roms", "two/Roms", "one/Games", "two/Games"]
            .iter()
            .map(|r| dir.path().join(r).join(Console::Gb.folder()))
            .collect();
        let cache = dir.path().join(Console::Gb.known());
        let mut found: Vec<PathBuf> = scan(Console::Gb, &dirs, &cache)
            .into_iter()
            .map(|g| g.path.strip_prefix(dir.path()).unwrap().to_path_buf())
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                "one/Games/GB/Link's Awakening.gb",
                "one/Roms/GB/Tetris (World).gb",
                "two/Games/GB/Kirby's Dream Land (USA, Europe).gb",
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn disc_images_and_the_newer_handhelds() {
        let dir = TempDir::new("cd-and-handhelds");
        let put = |folder: &str, names: &[&str]| {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            for name in names {
                fs::write(at.join(name), b"fixture").unwrap();
            }
            at
        };
        // A CD game is its cue sheet or a CHD: the tracks a cue lists are not games of their
        // own, and a zip is not taken.
        let cd = put(
            "PCECD",
            &[
                "Ys Book I & II (Japan).cue",
                "Ys Book I & II (Japan) (Track 01).bin",
                "Ys Book I & II (Japan) (Track 02).bin",
                "Gate of Thunder (USA).chd",
                "Other.zip",
            ],
        );
        let cache = dir.path().join(Console::PcEngineCd.known());
        let names = |games: Vec<Game>| -> Vec<String> {
            games.iter().map(|g| g.name().to_owned()).collect()
        };
        assert_eq!(
            names(scan(Console::PcEngineCd, std::slice::from_ref(&cd), &cache)),
            ["Gate of Thunder", "Ys Book I & II"]
        );
        let ngp = put(
            "NGP",
            &[
                "Puzzle Link (Europe).ngp",
                "Card Fighters (USA).ngc",
                "a.zip",
            ],
        );
        let cache = dir.path().join(Console::NeoGeoPocket.known());
        assert_eq!(
            scan(Console::NeoGeoPocket, std::slice::from_ref(&ngp), &cache).len(),
            3
        );
        let ws = put(
            "WS",
            &["Gunpey (Japan).ws", "Judgement Silversword (Japan).wsc"],
        );
        let cache = dir.path().join(Console::WonderSwan.known());
        assert_eq!(
            scan(Console::WonderSwan, std::slice::from_ref(&ws), &cache).len(),
            2
        );
        // A playlist is one game of several discs: the discs it lists aren't games of their own.
        let ps = put(
            "PS",
            &[
                "Gran Turismo 2 (USA) (Disc 1).chd",
                "Gran Turismo 2 (USA) (Disc 2).chd",
                "Gran Turismo (USA).chd",
                "Ape Escape (USA).cue",
                "Ape Escape (USA).bin",
            ],
        );
        fs::write(
            ps.join("Gran Turismo 2 (USA).m3u"),
            "# both discs\nGran Turismo 2 (USA) (Disc 1).chd\nGran Turismo 2 (USA) (Disc 2).chd\n",
        )
        .unwrap();
        let cache = dir.path().join(Console::PlayStation.known());
        assert_eq!(
            names(scan(
                Console::PlayStation,
                std::slice::from_ref(&ps),
                &cache
            )),
            ["Ape Escape", "Gran Turismo", "Gran Turismo 2"]
        );
        // Outside their folders, the extensions say whose they are.
        let console = |name: &str| read_one(&dir.path().join(name)).map(|g| g.console);
        fs::write(dir.path().join("x.wsc"), b"fixture").unwrap();
        fs::write(dir.path().join("x.chd"), b"fixture").unwrap();
        fs::write(dir.path().join("x.fds"), b"fixture").unwrap();
        assert_eq!(console("x.wsc"), Some(Console::WonderSwan));
        assert_eq!(console("x.chd"), Some(Console::PcEngineCd));
        assert_eq!(console("x.fds"), Some(Console::Fds));
        assert_eq!(Console::from_folder("SMS"), Some(Console::MasterSystem));
    }

    /// A PSP game is a UMD's image (.iso, .cso or .chd), never zipped, or an EBOOT.PBP: on its
    /// own, or a download in a folder of its own, named after the folder rather than "EBOOT".
    #[test]
    fn psp_images_and_downloads() {
        let dir = TempDir::new("psp");
        let psp = dir.path().join("Roms").join(Console::Psp.folder());
        let put = |name: &str| {
            let p = psp.join(name);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"fixture").unwrap();
            p
        };
        put("Lumen Drift (USA).iso");
        put("Tiny Racers (Europe).cso");
        put("Orbit Golf (Japan).chd");
        put("Night Ferry (USA).pbp");
        put("Not a Game (USA).zip");
        let eboot = put("Pocket Pilots/EBOOT.PBP");
        put("Pocket Pilots/ICON0.PNG");
        put("Shadow Ink/eboot.pbp");
        // Its box art's folder, and a folder with no EBOOT.PBP in it, are no games.
        put("Imgs/Pocket Pilots.png");
        put("Empty Folder/readme.txt");
        let cache = dir.path().join(Console::Psp.known());
        let games = scan(Console::Psp, std::slice::from_ref(&psp), &cache);
        assert_eq!(
            names(&games),
            [
                "Lumen Drift",
                "Night Ferry",
                "Orbit Golf",
                "Pocket Pilots",
                "Shadow Ink",
                "Tiny Racers"
            ]
        );
        let pilots = games.iter().find(|g| g.path == eboot).unwrap();
        assert_eq!(pilots.stem, "Pocket Pilots");
        assert_eq!(pilots.key(), "PSP/Pocket Pilots");
        // Its art and the rest are beside the console's games, not in its own folder.
        assert_eq!(pilots.dir(), psp);
        assert_eq!(pilots.art("Imgs"), psp.join("Imgs/Pocket Pilots.png"));
        // Read again from the cache, it is the same game.
        let again = scan(Console::Psp, std::slice::from_ref(&psp), &cache);
        assert_eq!(names(&again), names(&games));
        // Started on its own (`dslot --launch`), too.
        let one = read_one(&eboot).unwrap();
        assert_eq!(
            (one.console, one.stem.as_str()),
            (Console::Psp, "Pocket Pilots")
        );
        assert_eq!(one.dir(), psp);
        let iso = read_one(&psp.join("Lumen Drift (USA).iso")).unwrap();
        assert_eq!((iso.console, iso.name()), (Console::Psp, "Lumen Drift"));
        assert_eq!(iso.dir(), psp);
        // Outside its folder, a .cso is the PSP's.
        fs::write(dir.path().join("x.cso"), b"fixture").unwrap();
        assert_eq!(
            read_one(&dir.path().join("x.cso")).map(|g| g.console),
            Some(Console::Psp)
        );
    }

    /// MAME sets (zipped or 7-Zipped), named by the list an emulator gives (`[games]`).
    #[test]
    fn game_and_watch_sets_named_by_a_list() {
        let dir = TempDir::new("gamewatch-sets");
        let folder = dir.path().join("GW");
        fs::create_dir(&folder).unwrap();
        for name in ["gnw_dkjr.7z", "gnw_ball.zip", "Parachute.mgw"] {
            fs::write(folder.join(name), b"fixture").unwrap();
        }
        let list = dir.path().join("units.tsv");
        fs::write(
            &list,
            "gnw_dkjr\tDonkey Kong Jr.\tDJ-101\t1982\tNew Wide Screen\ngnw_ball\tBall\n",
        )
        .unwrap();
        let text = format!(
            "name = \"inktick\"\n[systems]\nGW = [\"/usr/bin/inktick\", \"{{rom}}\"]\n[games]\nGW = \"{}\"\n",
            list.display()
        );
        let emulators =
            crate::emulator::Emulators::assume_installed([("inktick".to_owned(), text)]);
        let cache = dir.path().join(Console::GameWatch.known());
        let mut games = scan(Console::GameWatch, std::slice::from_ref(&folder), &cache);
        assert_eq!(games.len(), 3);
        name_from_lists(&mut games, &emulators);
        let dkjr = games.iter().find(|g| g.stem == "gnw_dkjr").unwrap();
        assert_eq!(
            dkjr.title,
            [
                "Donkey Kong Jr.",
                "DJ-101  \u{b7}  1982  \u{b7}  New Wide Screen"
            ]
        );
        let ball = games.iter().find(|g| g.stem == "gnw_ball").unwrap();
        assert_eq!(ball.title, ["Ball"]);
        // Not listed: named by its file, as before.
        assert!(games.iter().any(|g| g.name() == "Parachute"));
    }

    /// Arcade sets named by their emulator's list; a board's BIOS set is no game.
    #[test]
    fn arcade_sets_named_by_a_list_bios_left_out() {
        let dir = TempDir::new("arcade-sets");
        let folder = dir.path().join("ARCADE");
        fs::create_dir(&folder).unwrap();
        for name in [
            "mslug.zip",
            "sf2.7z",
            "neogeo.zip",
            "PGM.zip",
            "unknown.zip",
        ] {
            fs::write(folder.join(name), b"fixture").unwrap();
        }
        let list = dir.path().join("arcade.tsv");
        fs::write(
            &list,
            "# a comment\nmslug\tMetal Slug - Super Vehicle-001\tNazca\t1996\tNeo Geo\nsf2\tStreet Fighter II\tCapcom\t1991\tCPS-1\n",
        )
        .unwrap();
        let text = format!(
            "name = \"FinalBurn Neo (nibcase)\"\n[systems]\nARCADE = [\"/usr/bin/nibcase\", \"{{rom}}\"]\n[games]\nARCADE = \"{}\"\n",
            list.display()
        );
        let emulators =
            crate::emulator::Emulators::assume_installed([("nibcase-fbneo".to_owned(), text)]);
        let cache = dir.path().join(Console::Arcade.known());
        let mut games = scan(Console::Arcade, std::slice::from_ref(&folder), &cache);
        let mut stems: Vec<&str> = games.iter().map(|g| g.stem.as_str()).collect();
        stems.sort();
        assert_eq!(stems, ["mslug", "sf2", "unknown"]);
        name_from_lists(&mut games, &emulators);
        let mslug = games.iter().find(|g| g.stem == "mslug").unwrap();
        assert_eq!(
            mslug.title,
            [
                "Metal Slug - Super Vehicle-001",
                "Nazca  \u{b7}  1996  \u{b7}  Neo Geo"
            ]
        );
        // Its board's family, the section of the page it is in.
        assert_eq!(mslug.group, "Neo Geo");
        // A set it doesn't list keeps its file's name.
        assert!(games.iter().any(|g| g.name() == "unknown"));
        // A set is the arcade's by its folder; a zip elsewhere is not.
        assert_eq!(
            read_one(&folder.join("mslug.zip")).map(|g| g.console),
            Some(Console::Arcade)
        );
        fs::write(dir.path().join("mslug.zip"), b"fixture").unwrap();
        assert_ne!(
            read_one(&dir.path().join("mslug.zip")).map(|g| g.console),
            Some(Console::Arcade)
        );
    }

    /// The Dreamcast's discs: a .gdi's tracks and a playlist's discs aren't games of their own;
    /// a .gdi and a .cdi are the Dreamcast's anywhere, a .chd or .cue by its folder.
    #[test]
    fn dreamcast_discs() {
        let dir = TempDir::new("dreamcast");
        let dc = dir.path().join("Roms").join(Console::Dreamcast.folder());
        fs::create_dir_all(&dc).unwrap();
        for name in [
            "Harbour Rally (USA).gdi",
            "Harbour Rally (USA) (Track 1).bin",
            "Harbour Rally (USA) (Track 2).raw",
            "Harbour Rally (USA) (Track 3).bin",
            "Kite Fighters (Japan).chd",
            "Moon Courier (Europe).cdi",
            "Paper Kingdom (USA).cue",
            "Paper Kingdom (USA).bin",
            "Long Road (USA) (Disc 1).chd",
            "Long Road (USA) (Disc 2).chd",
            "Notes.txt",
        ] {
            fs::write(dc.join(name), b"fixture").unwrap();
        }
        fs::write(
            dc.join("Long Road (USA).m3u"),
            "Long Road (USA) (Disc 1).chd\nLong Road (USA) (Disc 2).chd\n",
        )
        .unwrap();
        // A dump kept in a folder of its own is a folder on the shelf, its game named after
        // the file: `disc`.
        let own = dc.join("Night Shift (USA)");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("disc.gdi"), b"fixture").unwrap();
        fs::write(own.join("track03.bin"), b"fixture").unwrap();
        let cache = dir.path().join(Console::Dreamcast.known());
        let games = scan(Console::Dreamcast, std::slice::from_ref(&dc), &cache);
        let mut names: Vec<String> = games
            .iter()
            .filter(|g| !g.folder)
            .map(|g| g.title.join(" "))
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Harbour Rally",
                "Kite Fighters",
                "Long Road",
                "Moon Courier",
                "Paper Kingdom",
                "disc"
            ]
        );
        let folders: Vec<&str> = games
            .iter()
            .filter(|g| g.folder)
            .map(|g| g.name())
            .collect();
        assert_eq!(folders, ["Night Shift (USA)"]);
        assert_eq!(Console::from_folder("DREAMCAST"), Some(Console::Dreamcast));
        let console = |p: &Path| read_one(p).map(|g| g.console);
        assert_eq!(
            console(&dc.join("Kite Fighters (Japan).chd")),
            Some(Console::Dreamcast)
        );
        assert_eq!(
            console(&dc.join("Paper Kingdom (USA).cue")),
            Some(Console::Dreamcast)
        );
        for (file, whose) in [
            ("x.gdi", Console::Dreamcast),
            ("x.cdi", Console::Dreamcast),
            ("x.chd", Console::PcEngineCd),
            ("x.cue", Console::PcEngineCd),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(console(&dir.path().join(file)), Some(whose), "{file}");
        }
        assert!(crate::art::disc::is_disc(Console::Dreamcast));
    }

    /// A Nintendo 64 cart in each of its three byte orders, in its folder and out of it, and
    /// zipped in its folder.
    #[test]
    fn nintendo_64_carts_by_three_extensions() {
        let dir = TempDir::new("n64");
        let at = dir.path().join("N64");
        fs::create_dir_all(&at).unwrap();
        for file in ["Cube.z64", "Cube (little).n64", "Cube (swapped).v64"] {
            fs::write(at.join(file), b"fixture").unwrap();
            fs::write(dir.path().join(file), b"fixture").unwrap();
            for path in [at.join(file), dir.path().join(file)] {
                assert_eq!(
                    read_one(&path).map(|g| g.console),
                    Some(Console::N64),
                    "{}",
                    path.display()
                );
            }
        }
        let cache = dir.path().join(Console::N64.known());
        let games = scan(Console::N64, std::slice::from_ref(&at), &cache);
        assert_eq!(games.len(), 3);
        assert_eq!(Console::from_folder("N64"), Some(Console::N64));
        assert_eq!(Console::from_key("n64"), Some(Console::N64));
        assert!(!crate::art::has_shell(Console::N64));
    }

    /// PicoDrive's pages: Mega-CD discs and Pico carts by their folders, 32X carts by their
    /// extension too.
    #[test]
    fn mega_cd_32x_and_pico_by_folder() {
        let dir = TempDir::new("sega-addons");
        for (folder, file, console) in [
            ("SEGACD", "Sonic CD.chd", Console::MegaCd),
            ("SEGACD", "Lunar.cue", Console::MegaCd),
            ("32X", "Knuckles Chaotix.32x", Console::Sega32x),
            ("PICO", "Sonic Gameworld.md", Console::Pico),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&at.join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
            let cache = dir.path().join(console.known());
            let games = scan(console, std::slice::from_ref(&at), &cache);
            assert!(games.iter().any(|g| g.path.ends_with(file)), "{file}");
        }
        // Outside their folders a .cue stays the PC Engine CD's, a .md the Mega Drive's, and a
        // .32x is the 32X's.
        for (file, console) in [
            ("x.cue", Console::PcEngineCd),
            ("x.md", Console::MegaDrive),
            ("x.32x", Console::Sega32x),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&dir.path().join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
        }
    }

    /// The Virtual Boy, Pokémon Mini and Supervision pages: carts by their folders and by
    /// their extensions; a `.bin` is the Supervision's only in its folder.
    #[test]
    fn virtual_boy_pokemon_mini_and_supervision() {
        let dir = TempDir::new("small-handhelds");
        for (folder, file, console) in [
            ("VB", "Wario Land.vb", Console::VirtualBoy),
            ("VB", "Red Alarm.vboy", Console::VirtualBoy),
            ("VB", "Teleroboxer.zip", Console::VirtualBoy),
            ("POKE", "Party Mini.min", Console::PokemonMini),
            ("POKE", "Puzzle Collection.zip", Console::PokemonMini),
            ("SUPERVISION", "Crystball.sv", Console::Supervision),
            ("SUPERVISION", "Hash Blocks.bin", Console::Supervision),
            ("SUPERVISION", "Carrier.zip", Console::Supervision),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&at.join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
            let cache = dir.path().join(console.known());
            let games = scan(console, std::slice::from_ref(&at), &cache);
            assert!(games.iter().any(|g| g.path.ends_with(file)), "{file}");
            assert_eq!(Console::from_folder(folder), Some(console));
        }
        // Outside their folders the extension decides, and a .bin stays the Mega Drive's.
        for (file, console) in [
            ("x.vb", Console::VirtualBoy),
            ("x.vboy", Console::VirtualBoy),
            ("x.min", Console::PokemonMini),
            ("x.sv", Console::Supervision),
            ("x.bin", Console::MegaDrive),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&dir.path().join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
        }
        // Their names come from their files, less what is in brackets.
        let at = dir.path().join("VB");
        fs::write(at.join("Galactic Pinball (Japan, USA).vb"), b"fixture").unwrap();
        let game = read_one(&at.join("Galactic Pinball (Japan, USA).vb")).unwrap();
        assert_eq!(game.name(), "Galactic Pinball");
    }

    /// Atari 2600 and 7800 carts: by their own extensions anywhere, and a `.bin` by its folder.
    #[test]
    fn atari_2600_and_7800_carts() {
        let dir = TempDir::new("atari");
        for (folder, file, console) in [
            ("A2600", "Coast.a26", Console::Atari2600),
            ("A2600", "Harbour.bin", Console::Atari2600),
            ("A7800", "Coast.a78", Console::Atari7800),
            ("A7800", "Harbour.bin", Console::Atari7800),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&at.join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
            let cache = dir.path().join(console.known());
            let games = scan(console, std::slice::from_ref(&at), &cache);
            assert!(games.iter().any(|g| g.path.ends_with(file)), "{file}");
        }
        // Outside their folders .a26 and .a78 are still theirs; a .bin is the Mega Drive's.
        for (file, console) in [
            ("x.a26", Console::Atari2600),
            ("x.a78", Console::Atari7800),
            ("x.bin", Console::MegaDrive),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&dir.path().join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
        }
        assert_eq!(Console::from_folder("A2600"), Some(Console::Atari2600));
        assert_eq!(Console::from_folder("A7800"), Some(Console::Atari7800));
        // A 7800 cart may be zipped; a 2600 cart not.
        assert!(Console::Atari7800.takes("zip") && !Console::Atari2600.takes("zip"));
    }

    /// The ColecoVision's, Intellivision's and Vectrex's pages: a `.col`, `.int` or `.vec`
    /// anywhere, and in their folders the names the dumps also go by (`.rom`, `.bin`, `.gam`),
    /// zipped too. Outside them a `.bin` stays the Mega Drive's.
    #[test]
    fn colecovision_intellivision_and_vectrex() {
        let dir = TempDir::new("early-consoles");
        for (folder, file, console) in [
            ("COLECO", "Zaxxon.col", Console::ColecoVision),
            ("COLECO", "Venture.rom", Console::ColecoVision),
            ("COLECO", "Carnival.bin", Console::ColecoVision),
            ("COLECO", "Looping.col.zip", Console::ColecoVision),
            ("INTV", "Astrosmash.int", Console::Intellivision),
            ("INTV", "4-Tris.bin", Console::Intellivision),
            ("INTV", "Utopia.rom", Console::Intellivision),
            ("VECTREX", "Scramble.vec", Console::Vectrex),
            ("VECTREX", "Rip-Off.gam", Console::Vectrex),
            ("VECTREX", "Thrust.bin", Console::Vectrex),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&at.join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
            let cache = dir.path().join(console.known());
            let games = scan(console, std::slice::from_ref(&at), &cache);
            assert!(games.iter().any(|g| g.path.ends_with(file)), "{file}");
        }
        for (file, console) in [
            ("x.col", Some(Console::ColecoVision)),
            ("x.int", Some(Console::Intellivision)),
            ("x.vec", Some(Console::Vectrex)),
            ("x.bin", Some(Console::MegaDrive)),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&dir.path().join(file)).map(|g| g.console),
                console,
                "{file}"
            );
        }
        for (console, folder) in [
            (Console::ColecoVision, "COLECO"),
            (Console::Intellivision, "INTV"),
            (Console::Vectrex, "VECTREX"),
        ] {
            assert_eq!(Console::from_folder(folder), Some(console));
            assert!(Console::ALL.contains(&console) && Console::PAGES.contains(&console));
        }
    }

    /// The SuperGrafx's cards by their folder or their .sgx; PC-FX and Neo Geo CD discs by
    /// their folders, a cue sheet's tracks and a playlist's discs not games of their own.
    #[test]
    fn supergrafx_pc_fx_and_neo_geo_cd_by_folder() {
        let dir = TempDir::new("nec-snk");
        for (folder, file, console) in [
            ("SGFX", "Aldynes.sgx", Console::SuperGrafx),
            ("SGFX", "Daimakaimura.pce", Console::SuperGrafx),
            ("SGFX", "Battle Ace.zip", Console::SuperGrafx),
            ("PCFX", "Zenki.chd", Console::PcFx),
            ("PCFX", "Battle Heat.cue", Console::PcFx),
            ("PCFX", "Dragon Knight 4.m3u", Console::PcFx),
            ("NEOCD", "Metal Slug.chd", Console::NeoGeoCd),
            ("NEOCD", "Samurai Shodown RPG.cue", Console::NeoGeoCd),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            fs::write(at.join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&at.join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
            assert_eq!(Console::from_folder(folder), Some(console));
        }
        let found = |console: Console| {
            let at = dir.path().join(console.folder());
            let cache = dir.path().join(console.known());
            let mut stems: Vec<String> = scan(console, std::slice::from_ref(&at), &cache)
                .into_iter()
                .map(|g| g.stem)
                .collect();
            stems.sort();
            stems
        };
        // A cue sheet's tracks, and the discs a playlist lists, are not games of their own.
        let pcfx = dir.path().join("PCFX");
        fs::write(pcfx.join("Battle Heat (Track 1).bin"), b"track").unwrap();
        fs::write(
            pcfx.join("Dragon Knight 4.m3u"),
            "Dragon Knight 4 (Disc 1).chd\nDragon Knight 4 (Disc 2).chd\n",
        )
        .unwrap();
        for disc in [
            "Dragon Knight 4 (Disc 1).chd",
            "Dragon Knight 4 (Disc 2).chd",
        ] {
            fs::write(pcfx.join(disc), b"disc").unwrap();
        }
        assert_eq!(
            found(Console::PcFx),
            ["Battle Heat", "Dragon Knight 4", "Zenki"]
        );
        let neocd = dir.path().join("NEOCD");
        fs::write(neocd.join("Samurai Shodown RPG (Track 02).bin"), b"track").unwrap();
        fs::write(neocd.join("Samurai Shodown RPG.zip"), b"never zipped").unwrap();
        assert_eq!(
            found(Console::NeoGeoCd),
            ["Metal Slug", "Samurai Shodown RPG"]
        );
        assert_eq!(
            found(Console::SuperGrafx),
            ["Aldynes", "Battle Ace", "Daimakaimura"]
        );
        // Outside their folders a .sgx is the SuperGrafx's; a .pce, .cue and .chd are whose
        // they were.
        for (file, console) in [
            ("x.sgx", Console::SuperGrafx),
            ("x.pce", Console::PcEngine),
            ("x.cue", Console::PcEngineCd),
            ("x.chd", Console::PcEngineCd),
        ] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            assert_eq!(
                read_one(&dir.path().join(file)).map(|g| g.console),
                Some(console),
                "{file}"
            );
        }
    }

    /// PICO-8 carts: `.p8` and `.p8.png`, the picture its own box art; other pictures passed
    /// over. Named without either extension, as nibcase names their saves.
    #[test]
    fn pico8_carts_are_p8_and_p8_png() {
        let dir = TempDir::new("pico8");
        let at = dir.path().join("PICO8");
        fs::create_dir_all(at.join("Imgs")).unwrap();
        for file in [
            "Celeste.p8.png",
            "Jelpi (demo).P8.PNG",
            "Dank Tomb.p8",
            "screenshot.png",
            "Imgs/Dank Tomb.png",
        ] {
            fs::write(at.join(file), b"fixture").unwrap();
        }
        let cache = dir.path().join(Console::Pico8.known());
        let mut games = scan(Console::Pico8, std::slice::from_ref(&at), &cache);
        games.sort_by(|a, b| a.stem.cmp(&b.stem));
        let stems: Vec<&str> = games.iter().map(|g| g.stem.as_str()).collect();
        assert_eq!(stems, ["Celeste", "Dank Tomb", "Jelpi (demo)"]);
        assert_eq!(games[2].name(), "Jelpi");
        // The picture cart is its own art; the text cart's is the player's, in Imgs/.
        assert_eq!(games[0].art("Imgs"), at.join("Celeste.p8.png"));
        assert_eq!(games[1].art("Imgs"), at.join("Imgs/Dank Tomb.png"));
        assert_eq!(games[0].art("Labels"), at.join("Labels/Celeste.png"));
        // The player's own picture wins.
        fs::write(at.join("Imgs/Celeste.png"), b"fixture").unwrap();
        assert_eq!(games[0].art("Imgs"), at.join("Imgs/Celeste.png"));
        assert_eq!(games[0].key(), "PICO8/Celeste");
        // Known by their folder (Sega's Pico keeps PICO) or by both extensions together.
        assert_eq!(Console::from_folder("PICO8"), Some(Console::Pico8));
        assert_eq!(Console::from_folder("PICO"), Some(Console::Pico));
        for (file, console) in [("x.p8", Console::Pico8), ("y.p8.png", Console::Pico8)] {
            fs::write(dir.path().join(file), b"fixture").unwrap();
            let game = read_one(&dir.path().join(file)).unwrap();
            assert_eq!((game.console, game.stem.len()), (console, 1), "{file}");
        }
        assert_eq!(rom_name(Path::new("a.b.p8.png")).as_deref(), Some("a.b"));
        assert_eq!(rom_name(Path::new("a.p8.png.zip")).as_deref(), Some("a"));
        assert_eq!(rom_name(Path::new("a.p8.zip")).as_deref(), Some("a"));
        assert_eq!(rom_name(Path::new("a.png.zip")).as_deref(), Some("a.png"));
        assert_eq!(rom_name(Path::new(".p8.png")).as_deref(), Some(".p8"));
        assert!(!is_p8_png(Path::new("Imgs/Celeste.png")));
    }

    /// The other fantasy consoles' carts, and the Arduboy's games: each known in its folder
    /// and, outside it, by its extension; zipped or not.
    #[test]
    fn small_systems_carts() {
        let dir = TempDir::new("small-systems");
        for (console, folder, files, stems) in [
            (
                Console::Tic80,
                "TIC80",
                ["Quest (v1.2).tic", "Tetris.tic.zip"],
                ["Quest (v1.2)", "Tetris"],
            ),
            (
                Console::Wasm4,
                "WASM4",
                ["antcopter.wasm", "2048.wasm.zip"],
                ["2048", "antcopter"],
            ),
            (
                Console::Arduboy,
                "ARDUBOY",
                ["Dazzle Dash.arduboy", "ArduChess.hex"],
                ["ArduChess", "Dazzle Dash"],
            ),
        ] {
            let at = dir.path().join(folder);
            fs::create_dir_all(&at).unwrap();
            for file in files {
                fs::write(at.join(file), b"fixture").unwrap();
            }
            fs::write(at.join("notes.txt"), b"fixture").unwrap();
            let cache = dir.path().join(console.known());
            let mut games = scan(console, std::slice::from_ref(&at), &cache);
            games.sort_by(|a, b| a.stem.cmp(&b.stem));
            let found: Vec<&str> = games.iter().map(|g| g.stem.as_str()).collect();
            assert_eq!(found, stems, "{folder}");
            assert_eq!(Console::from_folder(folder), Some(console));
            // Outside its folder, the first file's extension says whose it is.
            fs::write(dir.path().join(files[0]), b"fixture").unwrap();
            let one = read_one(&dir.path().join(files[0])).unwrap();
            assert_eq!(one.console, console, "{}", files[0]);
        }
    }

    #[test]
    fn game_and_watch_units_by_their_file_names() {
        let dir = TempDir::new("gamewatch");
        let folder = dir.path().join("GW");
        fs::create_dir(&folder).unwrap();
        for name in [
            "Donkey Kong (Nintendo, Multi Screen).mgw",
            "Fire (Nintendo, Wide Screen).mgw.zip",
            "Parachute.MGW",
            "notes.txt",
        ] {
            fs::write(folder.join(name), b"fixture").unwrap();
        }
        let cache = dir.path().join(Console::GameWatch.known());
        let games = scan(Console::GameWatch, std::slice::from_ref(&folder), &cache);
        let names: Vec<&str> = games.iter().map(Game::name).collect();
        assert_eq!(names, ["Donkey Kong", "Fire", "Parachute"]);
        assert!(games
            .iter()
            .all(|g| g.serial().is_empty() && g.icon.is_none()));
        let game = read_one(&folder.join("Fire (Nintendo, Wide Screen).mgw.zip")).unwrap();
        assert_eq!(
            (game.console, game.stem.as_str()),
            (Console::GameWatch, "Fire (Nintendo, Wide Screen)")
        );
        assert_eq!(Console::from_folder("GW"), Some(Console::GameWatch));
    }

    #[test]
    fn sega_and_lynx_folders_archives_and_cache() {
        for (console, names) in [
            (
                Console::MegaDrive,
                vec![
                    "Coast (World).md",
                    "Harbour.gen.zip",
                    "Moss.smd",
                    "River.bin",
                ],
            ),
            (
                Console::GameGear,
                vec!["Coast (World).GG", "Harbour.gg.zip"],
            ),
            (Console::Lynx, vec!["Coast (World).lnx", "Harbour.lnx.zip"]),
        ] {
            let dir = TempDir::new(console.key());
            let folder = dir.path().join(console.folder());
            fs::create_dir(&folder).unwrap();
            for name in &names {
                fs::write(folder.join(name), b"fixture").unwrap();
            }
            fs::write(folder.join("ignore.txt"), b"not a cartridge").unwrap();
            let cache = dir.path().join(console.known());
            let games = scan(console, std::slice::from_ref(&folder), &cache);
            assert_eq!(games.len(), names.len());
            assert!(games
                .iter()
                .all(|g| g.console == console && g.code.is_empty() && g.serial().is_empty()));
            assert_eq!(
                scan(console, std::slice::from_ref(&folder), &cache).len(),
                names.len()
            );
            assert_eq!(
                games
                    .iter()
                    .find(|g| g.stem == "Coast (World)")
                    .unwrap()
                    .name(),
                "Coast"
            );
            for name in names {
                let game = read_one(&folder.join(name)).unwrap();
                assert_eq!(game.console, console);
                assert!(!game.stem.ends_with(&format!(".{}", console.ext())));
            }
        }
    }

    #[test]
    fn nes_games_names_and_cache() {
        let dir = TempDir::new("nes-games");
        let folder = dir.path().join("FC");
        fs::create_dir(&folder).unwrap();
        for name in [
            "Star Lantern (World).nes",
            "Paper Harbor.NES",
            "Red Boat.unf",
            "Green Bay.unif.zip",
        ] {
            fs::write(folder.join(name), b"NES\x1a").unwrap();
        }
        fs::write(folder.join("music.nsf"), b"not a cartridge").unwrap();
        fs::write(folder.join("disk.fds"), b"not a cartridge").unwrap();
        let cache = dir.path().join(Console::Nes.known());
        let games = scan(Console::Nes, std::slice::from_ref(&folder), &cache);
        assert_eq!(games.len(), 4);
        assert!(games
            .iter()
            .all(|g| g.console == Console::Nes && g.code.is_empty() && g.serial().is_empty()));
        let star = games
            .iter()
            .find(|g| g.stem == "Star Lantern (World)")
            .unwrap();
        assert_eq!(star.name(), "Star Lantern");
        assert_eq!(star.key(), "FC/Star Lantern (World)");
        assert_eq!(scan(Console::Nes, &[folder], &cache).len(), 4);
        for name in ["game.nes", "game.unf", "game.unif.zip", "game.NES.ZIP"] {
            let g = read_one(&dir.path().join(name)).unwrap();
            assert_eq!(g.console, Console::Nes);
            assert_eq!(g.stem, "game");
        }
    }

    /// Folders of games in a console's folder are listed as folders, each game in one knowing
    /// where it is; empty folders, hidden ones and DSlot's artwork are not.
    #[test]
    fn folders_of_games() {
        let dir = TempDir::new("folders");
        let gb = dir.path().join("Roms/GB");
        for sub in [
            "_chromatic/Hacks",
            "_chromatic/_HIDDEN",
            "_hidden",
            "Empty/Deeper",
            ".hidden",
            "Imgs",
        ] {
            fs::create_dir_all(gb.join(sub)).unwrap();
        }
        for name in [
            "Top.gb",
            "_chromatic/One.gb",
            "_chromatic/Hacks/Two.gb",
            ".hidden/Three.gb",
            "Imgs/Four.gb",
            "_hidden/Five.gb",
            "_chromatic/_HIDDEN/Six.gb",
        ] {
            fs::write(gb.join(name), b"not much").unwrap();
        }
        fs::write(gb.join("Imgs/_chromatic.png"), b"").unwrap();
        let cache = dir.path().join(Console::Gb.known());
        let games = scan(Console::Gb, std::slice::from_ref(&gb), &cache);
        let mut seen: Vec<(String, &str, bool)> = games
            .iter()
            .map(|g| (g.sub.clone(), g.stem.as_str(), g.folder))
            .collect();
        seen.sort();
        assert_eq!(
            seen,
            [
                (String::new(), "Top", false),
                (String::new(), "_chromatic", true),
                ("_chromatic".into(), "Hacks", true),
                ("_chromatic".into(), "One", false),
                ("_chromatic/Hacks".into(), "Two", false),
            ]
        );
        let chromatic = games.iter().find(|g| g.stem == "_chromatic").unwrap();
        assert_eq!(chromatic.title[1], "2 games");
        assert_eq!(chromatic.art("Imgs"), gb.join("Imgs/_chromatic.png"));
        let two = games.iter().find(|g| g.stem == "Two").unwrap();
        assert_eq!(two.root_dir(), gb);
        assert_eq!(two.dir(), gb.join("_chromatic/Hacks"));
        // Its art beside it, else in the console's folder.
        assert_eq!(two.art("Imgs"), gb.join("_chromatic/Hacks/Imgs/Two.png"));
        fs::write(gb.join("Imgs/Two.png"), b"").unwrap();
        assert_eq!(two.art("Imgs"), gb.join("Imgs/Two.png"));
        // Read again from what was known: the same.
        assert_eq!(scan(Console::Gb, &[gb], &cache).len(), games.len());
    }

    /// A folder of games' `_` is left off its name where the setting says, unless that leaves
    /// nothing.
    #[test]
    fn folder_names() {
        assert_eq!(folder_name("_chromatic", true), "chromatic");
        assert_eq!(folder_name("__old", true), "old");
        assert_eq!(folder_name("_chromatic", false), "_chromatic");
        assert_eq!(folder_name("RPGs", true), "RPGs");
        assert_eq!(folder_name("___", true), "___");
        let folder = |stem: &str| Game {
            console: Console::Gb,
            path: PathBuf::from(stem),
            stem: stem.into(),
            code: String::new(),
            title: vec![stem.into(), "2 games".into()],
            icon: None,
            cover: None,
            gone: false,
            group: String::new(),
            folder: true,
            sub: String::new(),
        };
        let mut games = vec![folder("_chromatic"), folder("RPGs")];
        assert_eq!(name_folders(&mut games, true), [0]);
        assert_eq!(games[0].name(), "chromatic");
        assert!(name_folders(&mut games, true).is_empty());
        assert_eq!(name_folders(&mut games, false), [0]);
        assert_eq!(games[0].name(), "_chromatic");
    }

    #[test]
    fn snes_games_names_and_cache() {
        let dir = TempDir::new("rom-snes");
        make_demo(&dir.path().join("Roms")).unwrap();
        let snes = dir.path().join("Roms/SFC");
        fs::write(snes.join("Harbor (Europe).SMC"), b"bad header").unwrap();
        fs::write(snes.join("Moss.sfc.zip"), b"bad zip").unwrap();
        fs::write(snes.join(".hidden.sfc"), b"").unwrap();
        fs::write(snes.join("notes.txt"), b"").unwrap();
        let cache = dir.path().join(Console::Snes.known());
        let games = scan(Console::Snes, std::slice::from_ref(&snes), &cache);
        assert_eq!(
            names(&games),
            ["Cloud Orchard", "Harbor", "Moon Bay", "Moss"]
        );
        assert_eq!(games[0].serial(), "SHVC-ACOJ-JPN");
        assert_eq!(games[2].serial(), "SNS-AMBE-USA");
        assert_eq!(games[2].title[1], "Nintendo");
        assert_eq!(games[3].art("Imgs"), snes.join("Imgs/Moss.png"));
        assert_eq!(games[3].key(), "SFC/Moss");
        fs::write(&games[2].path, b"changed since scan").unwrap();
        let again = scan(Console::Snes, std::slice::from_ref(&snes), &cache);
        assert_eq!(again[2].code, "AMBE");
        for name in ["Moon.sfc", "Moon.SMC", "Moon.smc.zip", "Moon.sfc.ZIP"] {
            let game = read_one(&dir.path().join(name)).unwrap();
            assert_eq!(game.console, Console::Snes, "{name}");
            assert_eq!(game.stem, "Moon", "{name}");
        }
    }

    #[test]
    fn ds_games_and_the_known_file() {
        let dir = TempDir::new("rom-ds");
        make_demo(&dir.path().join("Roms")).unwrap();
        let (roms, known) = (
            vec![dir.path().join("Roms/NDS")],
            dir.path().join("cache/games.bin"),
        );
        let games = scan(Console::Ds, &roms, &known);
        // The banner's title, sorted by name.
        assert_eq!(
            names(&games),
            [
                "Kite & Compass",
                "Lantern Tide",
                "Mole Patrol",
                "Paper Harbor",
                "Sunday Circuit",
                "Vole Opera"
            ]
        );
        let lantern = &games[1];
        assert_eq!(
            (lantern.code.as_str(), lantern.serial().as_str()),
            ("ALTE", "NTR-ALTE-USA")
        );
        assert_eq!(lantern.title[1], "Harbor Works");
        assert!(lantern
            .icon
            .as_ref()
            .is_some_and(|i| i.w == 32 && i.h == 32));
        assert!(known.is_file());

        // A ROM known from before isn't read again: its title comes from the known file.
        fs::write(&lantern.path, b"not a ROM any more").unwrap();
        assert_eq!(scan(Console::Ds, &roms, &known)[1].name(), "Lantern Tide");
        // One gone is gone from the list, and from the file.
        fs::remove_file(&lantern.path).unwrap();
        assert_eq!(scan(Console::Ds, &roms, &known).len(), 5);
        assert_eq!(read_known(&known).unwrap().len(), 5);

        // A zipped DS game is listed by its file name; other files are not listed.
        fs::write(roms[0].join("Zebra Sprint (Europe).zip"), b"PK").unwrap();
        fs::write(roms[0].join("notes.txt"), b"").unwrap();
        fs::write(roms[0].join(".hidden.nds"), b"").unwrap();
        let games = scan(Console::Ds, &roms, &known);
        assert_eq!(
            games.last().map(|g| g.name()),
            Some("Zebra Sprint (Europe)")
        );
        assert_eq!(games.len(), 6);
    }

    /// The GBA DS page: the GBA folder's games whose cart codes GBA DS knows, with the folders
    /// that hold some; the same files as the GBA page's, kept by its own name.
    #[test]
    fn gba_ds_games() {
        let dir = TempDir::new("rom-gbads");
        let gba = dir.path().join("Roms/GBA");
        fs::create_dir_all(gba.join("Hacks")).unwrap();
        fs::create_dir_all(gba.join("Others")).unwrap();
        let rom = |code: &str| {
            let mut head = vec![0u8; 0xC0];
            head[0xAC..0xB0].copy_from_slice(code.as_bytes());
            head
        };
        for (name, code) in [
            ("Metroid Fusion (USA).gba", "AMTE"),
            ("Hacks/Fusion Recolour.gba", "AMTE"),
            ("Others/Some Puzzle (USA).gba", "ZZZE"),
            ("Tidepool Racer (USA).gba", "ATRE"),
        ] {
            fs::write(gba.join(name), rom(code)).unwrap();
        }
        fs::write(gba.join("Wario Land 4 (USA).zip"), zip(&rom("AWAE"), true)).unwrap();
        assert_eq!(Console::GbaDs.roms(), "GBA");
        let known = dir.path().join(Console::GbaDs.known());
        let dirs = std::slice::from_ref(&gba);
        let games = scan(Console::GbaDs, dirs, &known);
        let seen: Vec<(&str, &str, bool)> = games
            .iter()
            .map(|g| (g.sub.as_str(), g.stem.as_str(), g.folder))
            .collect();
        assert_eq!(
            seen,
            [
                ("Hacks", "Fusion Recolour", false),
                ("", "Hacks", true),
                ("", "Metroid Fusion (USA)", false),
                ("", "Wario Land 4 (USA)", false),
            ]
        );
        assert!(games.iter().all(|g| g.console == Console::GbaDs));
        assert_eq!(games[2].key(), "GBADS/Metroid Fusion (USA)");
        // Every GBA ROM's header is kept in mind, so that the others aren't read each time.
        assert_eq!(read_known(&known).unwrap().len(), 5);
        assert_eq!(scan(Console::GbaDs, dirs, &known).len(), 4);
        // The GBA page has them all.
        let all = scan(Console::Gba, dirs, &dir.path().join("gba.bin"));
        assert_eq!(all.iter().filter(|g| !g.folder).count(), 5);
        // A file in a folder named GBA is a GBA game, not this page's.
        let one = read_one(&gba.join("Metroid Fusion (USA).gba")).unwrap();
        assert_eq!(one.console, Console::Gba);
    }

    #[test]
    fn gba_games() {
        let dir = TempDir::new("rom-gba");
        make_demo(&dir.path().join("Roms")).unwrap();
        let gba = dir.path().join("Roms/GBA");
        // A zipped one, stored and deflated: only the start of its first file is read.
        let header = fs::read(gba.join("Tidepool Racer (USA).gba")).unwrap();
        fs::write(gba.join("Advance Rally (USA).zip"), zip(&header, true)).unwrap();
        fs::write(gba.join("Bright Lake (Japan).zip"), zip(&header, false)).unwrap();
        let games = scan(Console::Gba, &[gba], &dir.path().join("gba.bin"));
        assert_eq!(
            names(&games),
            [
                "Advance Rally",
                "Bright Lake",
                "Moth & Lamp",
                "Signal Hill",
                "Tidepool Racer"
            ]
        );
        let tidepool = &games[4];
        assert_eq!(
            (tidepool.serial().as_str(), tidepool.title[1].as_str()),
            ("AGB-ATRE-USA", "THQ")
        );
        assert_eq!(games[0].code, "ATRE");
        assert_eq!(games[1].code, "ATRE");
    }

    #[test]
    fn gb_games() {
        let dir = TempDir::new("rom-gb-games");
        let gb = dir.path().join("Roms/GB");
        fs::create_dir_all(&gb).unwrap();
        let mut rom = vec![0u8; 0x150];
        rom[0x134..0x13F].copy_from_slice(b"TETRIS DX\0\0");
        rom[0x13F..0x143].copy_from_slice(b"ATXE");
        rom[0x143] = 0x80;
        rom[0x14B] = 0x01;
        fs::write(gb.join("Prehistorik Man (USA, Europe).gb"), &rom).unwrap();
        // A Color game in the GB folder, zipped with its own extension kept.
        let zipped = gb.join("Tetris DX (World) (SGB Enhanced) (GB Compatible).gbc.zip");
        fs::write(&zipped, zip(&rom, true)).unwrap();
        fs::write(gb.join("Bubble Bobble (USA, Europe).zip"), zip(&rom, false)).unwrap();
        fs::write(gb.join("notes.txt"), "not a game").unwrap();
        let games = scan(
            Console::Gb,
            std::slice::from_ref(&gb),
            &dir.path().join("gb.bin"),
        );
        assert_eq!(
            names(&games),
            ["Bubble Bobble", "Prehistorik Man", "Tetris DX"]
        );
        let tetris = &games[2];
        // Its artwork and saves go by the name without .gbc.zip.
        assert_eq!(
            tetris.stem,
            "Tetris DX (World) (SGB Enhanced) (GB Compatible)"
        );
        assert_eq!(
            tetris.art("Imgs"),
            gb.join("Imgs/Tetris DX (World) (SGB Enhanced) (GB Compatible).png")
        );
        assert_eq!(tetris.code, "ATXE");

        // Outside a console's folder, a zip is the console of the extension under it.
        let loose = dir.path().join("Tetris DX (World).gbc.zip");
        fs::copy(&zipped, &loose).unwrap();
        let one = read_one(&loose).unwrap();
        assert_eq!(
            (one.console, one.stem.as_str()),
            (Console::Gbc, "Tetris DX (World)")
        );
        assert_eq!(
            rom_name(Path::new("Roms/NDS/Fossil (Europe).nds.zip")).as_deref(),
            Some("Fossil (Europe)")
        );
        assert_eq!(
            rom_name(Path::new("Roms/GB/Dr. Mario (World).zip")).as_deref(),
            Some("Dr. Mario (World)")
        );
    }

    /// A zip holding `data` as its first file, deflated or stored.
    fn zip(data: &[u8], deflate: bool) -> Vec<u8> {
        let packed = if deflate {
            miniz_oxide::deflate::compress_to_vec(data, 6)
        } else {
            data.to_vec()
        };
        let name = b"game.gba";
        let mut out = b"PK\x03\x04".to_vec();
        out.extend([20, 0, 0, 0]);
        out.extend((if deflate { 8u16 } else { 0 }).to_le_bytes());
        // Modification time and date, CRC (not checked).
        out.extend([0; 8]);
        out.extend((packed.len() as u32).to_le_bytes());
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((name.len() as u16).to_le_bytes());
        out.extend([0, 0]);
        out.extend(name);
        out.extend(packed);
        out
    }

    #[test]
    fn demo_app() {
        let dir = TempDir::new("rom-apps");
        let roms = dir.path().join("Roms");
        make_demo(&roms).unwrap();
        let found = nibkit::dslot::apps(std::slice::from_ref(&roms));
        let games = apps(&found);
        assert_eq!(games.len(), 1);
        let app = &games[0];
        assert_eq!(
            (app.console, app.name(), app.title[1].as_str()),
            (Console::Apps, "Tide Clock", "A demo app")
        );
        assert_eq!(app.path, roms.join("APPS/Tide Clock"));
        assert_eq!(app.art("Imgs"), roms.join("APPS/Tide Clock/icon.png"));
        assert_eq!(app.key(), "APPS/Tide Clock");
        assert_eq!(app_path(&found[0]), app.path);
    }

    #[test]
    fn tidy_names() {
        assert_eq!(
            tidy("Advance Wars 2 - Black Hole Rising (USA)"),
            "Advance Wars 2 - Black Hole Rising"
        );
        assert_eq!(
            tidy("Legend of Zelda, The - A Link to the Past (USA)"),
            "The Legend of Zelda - A Link to the Past"
        );
        assert_eq!(tidy("Urbz, The (Europe) (En,Fr,De) [!]"), "The Urbz");
        assert_eq!(tidy("Sims, An Odd Name"), "Sims, An Odd Name");
        // Nothing left once the brackets are gone: the file's name as it is.
        assert_eq!(tidy("(Test Cart)"), "(Test Cart)");
    }

    /// A CGB cart's header: an 11-character title, the game code, the CGB flag and a new licensee.
    #[test]
    fn gb_header() {
        let dir = TempDir::new("rom-gb");
        let mut rom = vec![0u8; 0x150];
        rom[0x134..0x13F].copy_from_slice(b"POKEMON_SLV");
        rom[0x13F..0x143].copy_from_slice(b"AAXE");
        rom[0x143] = 0x80;
        rom[0x144..0x146].copy_from_slice(b"01");
        rom[0x14B] = 0x33;
        let path = dir
            .path()
            .join("Pokemon - Silver Version (USA, Europe) (SGB Enhanced) (GB Compatible).gbc");
        fs::write(&path, &rom).unwrap();
        let (code, title, _) = parse_gb(&path, path.file_stem().unwrap().to_str().unwrap());
        assert_eq!(code, "AAXE");
        assert_eq!(title, ["Pokemon - Silver Version", "Nintendo"]);

        // An original DMG cart: 16-character title, old licensee byte, no code.
        let mut rom = vec![0u8; 0x150];
        rom[0x134..0x13D].copy_from_slice(b"TETRIS\0\0\0");
        rom[0x14B] = 0x01;
        fs::write(&path, &rom).unwrap();
        let (code, title, _) = parse_gb(&path, "");
        assert_eq!(code, "");
        assert_eq!(title, ["TETRIS", "Nintendo"]);
    }
}
