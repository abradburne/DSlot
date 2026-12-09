//! nibOS's rumble switches (`nib rumble`): whether games' rumble moves the motor. Each is a file
//! whose presence means off, in a folder the input group (the login user, so DSlot) may write;
//! nibos-input watches them and stops the motor at once when either is off. Games still see a
//! gamepad with rumble.
//!
//! - The system's, `/var/lib/nibos/rumble/off`, kept across restarts: the System page's Rumble
//!   switch, read and written as it is, never copied into DSlot's settings.
//! - The game's, `/run/nibos/rumble/game-off`: set before every game from its console's Rumble
//!   setting, and on again when the game exits.
//!
//! Where a folder is missing (the stock OS, a desktop, a nibOS without rumble) there is no switch:
//! the System page leaves the row out, and a game starts as it would have.

use std::io;
use std::path::PathBuf;

/// The system switch's folder, made by nibOS's tmpfiles.d/nibos-rumble.conf.
pub const SYSTEM_DIR: &str = "/var/lib/nibos/rumble";
/// The game switch's folder, in /run: gone at every restart.
pub const GAME_DIR: &str = "/run/nibos/rumble";

/// A switch: a file in a folder, present meaning off.
#[derive(Clone, Debug)]
pub struct Switch {
    dir: PathBuf,
    name: &'static str,
}

impl Switch {
    pub fn new(dir: impl Into<PathBuf>, name: &'static str) -> Switch {
        Switch {
            dir: dir.into(),
            name,
        }
    }

    /// nibOS's system switch.
    pub fn system() -> Switch {
        Switch::new(SYSTEM_DIR, "off")
    }

    /// nibOS's game switch.
    pub fn game() -> Switch {
        Switch::new(GAME_DIR, "game-off")
    }

    fn file(&self) -> PathBuf {
        self.dir.join(self.name)
    }

    /// Whether this system has the switch at all.
    pub fn there(&self) -> bool {
        self.dir.is_dir()
    }

    /// On or off, or `None` where there is no switch.
    pub fn read(&self) -> Option<bool> {
        self.there().then(|| !self.file().exists())
    }

    /// Turns it on (the file removed) or off (the file made, empty). Where there is no switch,
    /// nothing is done.
    pub fn set(&self, on: bool) -> io::Result<()> {
        if !self.there() {
            return Ok(());
        }
        let file = self.file();
        if on {
            match std::fs::remove_file(&file) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        } else {
            std::fs::write(&file, b"")
        }
    }
}

/// The game's switch, set for one game: on or off as its console has it while it runs, and on
/// again when it is dropped, however the game ended (an error starting it, put away, exited).
/// Set explicitly before every game, so one that ended with DSlot killed in between can't leave
/// rumble off for the next.
pub struct ForGame {
    switch: Switch,
}

impl ForGame {
    pub fn set(switch: Switch, on: bool) -> ForGame {
        if switch.there() {
            match switch.set(on) {
                Ok(()) => eprintln!(
                    "dslot: rumble {} for the game",
                    if on { "on" } else { "off" }
                ),
                Err(e) => eprintln!("dslot: rumble for the game: {e}"),
            }
        }
        ForGame { switch }
    }
}

impl Drop for ForGame {
    fn drop(&mut self) {
        if let Err(e) = self.switch.set(true) {
            eprintln!("dslot: rumble back on after the game: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;
    use std::path::Path;

    /// Whether `dir`'s switch file is there.
    fn off_in(dir: &Path, name: &str) -> bool {
        dir.join(name).exists()
    }

    #[test]
    fn a_switch_is_a_file_present_when_off() {
        let dir = TempDir::new("rumble-switch");
        let switch = Switch::new(dir.path(), "off");
        assert_eq!(switch.read(), Some(true));
        switch.set(false).unwrap();
        assert!(off_in(dir.path(), "off"));
        assert_eq!(switch.read(), Some(false));
        // Off twice, on twice: neither is an error.
        switch.set(false).unwrap();
        switch.set(true).unwrap();
        switch.set(true).unwrap();
        assert!(!off_in(dir.path(), "off"));
        assert_eq!(switch.read(), Some(true));
    }

    #[test]
    fn no_folder_no_switch() {
        let dir = TempDir::new("rumble-none");
        let switch = Switch::new(dir.path().join("missing"), "off");
        assert_eq!(switch.read(), None);
        switch.set(false).unwrap();
        assert!(!dir.path().join("missing").exists());
        drop(ForGame::set(switch, false));
    }

    #[test]
    fn a_game_sets_it_and_it_comes_back_on() {
        let dir = TempDir::new("rumble-game");
        let switch = Switch::new(dir.path(), "game-off");
        {
            let _game = ForGame::set(switch.clone(), false);
            assert!(off_in(dir.path(), "game-off"));
        }
        assert!(!off_in(dir.path(), "game-off"));

        // Left off by a game whose end DSlot never saw: the next game's console has it on.
        switch.set(false).unwrap();
        {
            let _game = ForGame::set(switch.clone(), true);
            assert!(!off_in(dir.path(), "game-off"));
        }
        assert!(!off_in(dir.path(), "game-off"));
    }
}
