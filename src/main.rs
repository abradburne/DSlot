//! DSlot: a game shelf for the Anbernic RG DS+. Boxes and details on the top screen, carts
//! over a slot on the touch screen; pushing a cart in starts the game in its emulator, and
//! leaving the game brings the shelf back. docs/architecture.md has the map of the code.

mod achievements;
mod art;
mod artwork;
mod bugreport;
mod details;
mod device;
mod drop;
mod emulator;
mod folders;
mod gfx;
mod kms;
mod launch;
mod library;
mod loader;
mod notices;
mod platform;
mod rescan;
mod resume;
mod rom;
mod rumble;
mod settings;
mod splash;
mod stats;
mod systems;
#[cfg(test)]
mod testing;
mod update;

mod ui;

use emulator::Emulators;
use launch::{Ended, Launch};
use rom::{Console, Game};
use settings::Settings;
use std::path::{Path, PathBuf};
use std::time::Instant;

const USAGE: &str = "usage: dslot [--roms DIR]... [--swap] [--shot FILE.png] [--press KEYS]
             [--make-demo DIR]

  --roms DIR       a Roms folder, with a folder for each console in it (NDS, GBA, ...);
                   repeatable (default: the cards' Roms folders)
  --swap           put the cart screen on the other panel
  --shot FILE      draw one frame to a PNG and exit
  --press KEYS     with --shot: keys to press first, e.g. Tab,Down,Right
  --make-demo DIR  write a Roms folder of tiny fake games for trying the shelf
  --launch ROM     start one game as the shelf would (its emulator, settings and saves
                   folder), without the shelf; exits with the emulator's status

  DSLOT_KMS=0      skip the shelf preview drawn through KMS while SDL and GL start
  DSLOT_PRELOAD=0  leave loading Mesa to SDL rather than starting it at once
  DSLOT_WAIT_FOR   a mount point to wait for (up to 3 s) before listing games
  DSLOT_SWAP=1     as --swap
  DSLOT_FPS=1      log the frame rate";

/// Powers both screens' backlights on.
fn light_both_screens() {
    for screen in [
        nibkit::screens::Screen::Top,
        nibkit::screens::Screen::Bottom,
    ] {
        nibkit::backlight::set_off(screen, false);
    }
}

/// Logs a stage of start-up against the kernel's clock, to show where the time goes.
/// The clock is CLOCK_BOOTTIME, to the millisecond (/proc/uptime only gives hundredths).
pub fn mark(stage: &str) {
    match uptime() {
        Some(t) => eprintln!("dslot: {t:.3} s {stage}"),
        None => eprintln!("dslot: ? s {stage}"),
    }
}

#[cfg(target_os = "linux")]
fn uptime() -> Option<f64> {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes the timespec it is given and nothing else.
    let ok = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) } == 0;
    ok.then(|| t.tv_sec as f64 + t.tv_nsec as f64 / 1e9)
}

#[cfg(not(target_os = "linux"))]
fn uptime() -> Option<f64> {
    None
}

fn main() {
    if let Err(e) = run() {
        eprintln!("dslot: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let dirs = platform::dirs();
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut opts = ui::Opts {
        cache: dirs.cache.clone(),
        swap: std::env::var("DSLOT_SWAP").is_ok_and(|v| v == "1"),
        shot: None,
        press: Vec::new(),
        searched: std::array::from_fn(|_| Default::default()),
        outputs: std::sync::Mutex::new(None),
        last_frame: std::sync::Mutex::new(None),
        update_announcements: Default::default(),
        notices: std::sync::Mutex::new(notices::Notices::system()),
        deferred_scan: std::sync::Mutex::new(Vec::new()),
        pending_folders: std::sync::Mutex::new(None),
        artwork: std::sync::Mutex::new(artwork::Runner::new(&dirs.cache, dirs.art_index.clone())),
    };

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or(format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--roms" => roots.push(value()?),
            "--shot" => opts.shot = Some(value()?),
            "--press" => {
                opts.press = value()?
                    .to_string_lossy()
                    .split(',')
                    .map(str::to_owned)
                    .collect()
            }
            "--swap" => opts.swap = !opts.swap,
            "--make-demo" => return rom::make_demo(&value()?).map_err(|e| e.to_string()),
            "--launch" => return launch_one(&value()?, &dirs),
            // For the docs: the start-up skeleton, both screens stacked, to a PNG.
            "--skeleton-shot" => {
                let (top, bot) = ui::skeleton(&gfx::Fonts::load());
                let mut px = top.px.clone();
                px.extend_from_slice(&bot.px);
                return gfx::save_png(&value()?, top.w as u32, (top.h + bot.h) as u32, &px);
            }
            // For packaging: nibOS's power-on picture (splash.rs).
            "--write-splash" => return splash::write(&value()?, 1024, 768),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg}\n{USAGE}")),
        }
    }
    let on_device = platform::on_device();
    // Mesa is loaded from the very start, on a thread, so it overlaps reading emulator
    // descriptions, notices, and KMS splash takeover (DSLOT_PRELOAD=0 for the other way).
    let preload = on_device && !std::env::var("DSLOT_PRELOAD").is_ok_and(|v| v == "0");
    let gl = preload.then(|| {
        std::thread::spawn(|| {
            platform::preload_gl();
            mark("GL libraries loaded");
        })
    });
    // Roms folders named on the command line stay as they are; the system's are read again
    // at each rescan, for a card put in or taken out since.
    let given_roots = !roots.is_empty();
    if !given_roots {
        roots = platform::rom_roots();
    }
    // The game folders a card should have, and doesn't yet (folders.rs): deferred until after
    // frame 0 so boot I/O isn't held up touching /mnt/roms before GL starts.
    *opts
        .pending_folders
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(roots.clone());

    mark("started");
    platform::check_user()?;
    // A player killed along with the DSlot that started it (a restart of the service) left a
    // screen it turned off dark: the shelf comes back on both.
    light_both_screens();
    // A long press of power (nibOS) asks for the power menu, from now on.
    let power = nibkit::power::watch();
    platform::refresh_power_on_hook();
    let hold_outputs = platform::SKELETON_START && on_device && opts.shot.is_none();
    let skeleton = hold_outputs && !std::env::var("DSLOT_KMS").is_ok_and(|v| v == "0");
    let splash = on_device && platform::splash_shown();
    if splash {
        mark("splash on screen");
    }
    // Parse the embedded fonts off the main thread when the splash is up (skeleton needs them
    // before KMS show; otherwise they aren't needed until Ui::new after SDL/GL open).
    let mut fonts_bg = splash.then(|| {
        std::thread::spawn(|| {
            let f = gfx::Fonts::load();
            mark("fonts loaded");
            f
        })
    });
    let mut fonts_fg = (!splash).then(|| {
        let f = gfx::Fonts::load();
        mark("fonts loaded");
        f
    });

    // Load emulators, stats, settings and list games on a background thread right away,
    // overlapping KMS splash takeover and SDL/GL initialization on the main thread.
    let wait_roms = on_device && !given_roots && roots.iter().any(|r| r == Path::new("/mnt/roms"));
    let is_shot = opts.shot.is_some();
    let bg_emulators_dirs = dirs.emulators.clone();
    let bg_stats_path = dirs.stats.clone();
    let bg_settings_path = dirs.settings.clone();
    let bg_legacy = settings::Legacy {
        settings_ini: dirs.legacy.settings_ini.clone(),
        launch_conf: dirs.legacy.launch_conf.clone(),
    };
    let bg_roots = roots.clone();
    let bg_cache = opts.cache.clone();
    let library_bg = std::thread::spawn(move || {
        // Pre-render the default shell and UI SDF assets immediately on a parallel thread before
        // `Emulators::load` and ROM scanning, so it finishes well before `ui::open` returns.
        let prewarm_bg = std::thread::spawn(move || {
            let shell = art::Shell::load();
            shell.prewarm(Console::Ds);
            if on_device {
                ui::prewarm_ui_assets(Console::Ds);
            }
            shell
        });
        let emulators = Emulators::load(&bg_emulators_dirs);
        let mut searched: [Vec<PathBuf>; Console::COUNT] =
            std::array::from_fn(|_| Default::default());
        let playable = |c: Console| !on_device || emulators.for_system(c.folder()).next().is_some();
        for console in Console::ALL.into_iter().filter(|&c| playable(c)) {
            searched[console as usize] = bg_roots.iter().map(|r| r.join(console.roms())).collect();
        }
        let stats = stats::Stats::load(bg_stats_path);
        // When settings.toml already exists (every boot after the first), load it before scanning
        // so we know the active page and can scan only that console before frame 0; the rest are
        // scanned by `rescan` right after frame 0 is shown.
        let early_settings = (on_device && !is_shot && bg_settings_path.exists())
            .then(|| Settings::load(bg_settings_path.clone(), &bg_legacy, &[], &emulators));
        let initial_consoles: Option<Vec<Console>> =
            early_settings.as_ref().and_then(|s| match s.page {
                rom::ShelfPage::Console(p) if !searched[p as usize].is_empty() => Some(vec![p]),
                rom::ShelfPage::Home => {
                    // Booting onto Home: scan only the consoles that appear in recent/favourite stats
                    // before frame 0 so boot stays fast; the remaining consoles scan after frame 0.
                    let paths = stats.recent_and_fave_paths();
                    let mut needed: Vec<Console> = Console::ALL
                        .into_iter()
                        .filter(|&c| {
                            !searched[c as usize].is_empty()
                                && paths.iter().any(|p| {
                                    searched[c as usize].iter().any(|dir| p.starts_with(dir))
                                })
                        })
                        .collect();
                    if needed.is_empty() {
                        if let Some(first) = Console::ALL
                            .into_iter()
                            .find(|&c| !searched[c as usize].is_empty())
                        {
                            needed.push(first);
                        }
                    }
                    (!needed.is_empty()).then_some(needed)
                }
                _ => None,
            });

        let spawn_scan = |console: Console, scan_dirs: Vec<PathBuf>, known: PathBuf| {
            std::thread::spawn(move || {
                if let Ok(dir) = std::env::var("DSLOT_WAIT_FOR") {
                    wait_for_mount(&dir);
                } else if wait_roms {
                    wait_for_mount("/mnt/roms");
                }
                nibkit::paths::wait_for_cards(CARD_WAIT);
                let games = rom::scan(console, &scan_dirs, &known);
                mark(&format!("{} games scanned", console.label()));
                games
            })
        };

        let scan_consoles: Vec<Console> = match &initial_consoles {
            Some(list) => list.clone(),
            None => Console::ALL
                .into_iter()
                .filter(|&s| !searched[s as usize].is_empty())
                .collect(),
        };
        let listings: Vec<_> = scan_consoles
            .into_iter()
            .map(|console| {
                spawn_scan(
                    console,
                    searched[console as usize].clone(),
                    bg_cache.join(console.known()),
                )
            })
            .collect();
        let mut games: Vec<Game> = Vec::new();
        for listing in listings {
            let found = listing.join().map_err(|_| "listing the games failed")?;
            if let Some(g) = found.first() {
                eprintln!(
                    "dslot: {} {} games in {:?}",
                    found.len(),
                    g.console.label(),
                    searched[g.console as usize]
                );
            }
            games.extend(found);
        }
        let mut deferred = Vec::new();
        if let Some(scanned) = initial_consoles {
            let others: Vec<Console> = Console::ALL
                .into_iter()
                .filter(|s| !scanned.contains(s) && !searched[*s as usize].is_empty())
                .collect();
            if games.is_empty() {
                let rest: Vec<_> = others
                    .into_iter()
                    .map(|c| spawn_scan(c, searched[c as usize].clone(), bg_cache.join(c.known())))
                    .collect();
                for listing in rest {
                    games.extend(listing.join().map_err(|_| "listing the games failed")?);
                }
            } else {
                deferred = others;
            }
        }
        rom::name_from_lists(&mut games, &emulators);
        let apps = nibkit::dslot::apps(&bg_roots);
        if !apps.is_empty() {
            eprintln!("dslot: {} apps", apps.len());
        }
        games.extend(rom::apps(&apps));
        let settings = early_settings
            .unwrap_or_else(|| Settings::load(bg_settings_path, &bg_legacy, &games, &emulators));
        let shell = prewarm_bg.join().unwrap_or_else(|_| art::Shell::load());
        mark("stats and settings loaded");
        Ok::<_, String>((
            emulators, searched, stats, settings, games, apps, deferred, shell,
        ))
    });

    // DSlot's own hold on the screens (kms), opened now, while no one else has them, and kept:
    // the shelf's layout, empty, at once (the shelf comes up over it), and later the shelf's
    // last frame between it and a game.
    if hold_outputs {
        match kms::Kms::open(opts.swap) {
            Ok(mut out) => {
                if skeleton && !splash {
                    let (top, bot) = ui::skeleton(fonts_fg.as_ref().expect("fonts loaded"));
                    out.show(&[&top, &bot])?;
                    mark("skeleton shown");
                } else if let (true, Some([top, bot])) =
                    (splash, splash::read_xrgb(platform::SPLASH_PICTURES))
                {
                    // The splash's picture again, in DSlot's buffers: nothing changes on screen,
                    // but what SDL finds there when it starts, and puts back when it lets go of
                    // the screens for a game, is now DSlot's, which lasts. The splash program's
                    // goes when it exits (as DSlot's first frame is up), and SDL putting that
                    // back failed ("Could not restore CRTC"), leaving a screen dark for a moment.
                    match out.show_xrgb(&[&top, &bot]) {
                        Ok(()) => mark("splash taken over"),
                        Err(e) => eprintln!("dslot: KMS: {e}"),
                    }
                }
                *opts.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Some(out);
            }
            Err(e) => eprintln!("dslot: KMS: {e}"),
        }
    }

    // SDL's start needs the loader's lock, which dlopen holds.
    if let Some(t) = gl {
        let _ = t.join();
    }
    let mut screens = Some(ui::open(&opts)?);
    let (mut emulators, searched, mut stats, mut settings, mut games, mut apps, deferred, shell) =
        library_bg
            .join()
            .map_err(|_| "loading the library failed")??;
    opts.searched = searched;
    if !deferred.is_empty() {
        *opts.deferred_scan.lock().unwrap_or_else(|e| e.into_inner()) = deferred;
    }
    let fonts = match fonts_fg.take() {
        Some(f) => f,
        None => fonts_bg
            .take()
            .expect("fonts spawned")
            .join()
            .map_err(|_| "loading the fonts failed")?,
    };

    // Games copied onto the cards or deleted from them from now on, and cards put in or out.
    let folders = |opts: &ui::Opts| rescan::Folders {
        searched: opts.searched.clone(),
        cache: opts.cache.clone(),
    };
    let rescan = rescan::Rescan::start(folders(&opts));
    // RetroAchievements: the sign-in kept and the lookups' cache.
    let ra = achievements::Ra::new(dirs.achievements.clone(), &opts.cache);

    let mut back: Option<ui::Back> = None;
    let mut refresh = false;
    loop {
        if refresh {
            let put_away = back.as_ref().is_some_and(|b| b.put_away);
            let selected = back
                .as_ref()
                .and_then(|b| games.get(b.game))
                .map(|g| (g.console, g.path.clone()));
            emulators = Emulators::load(&dirs.emulators);
            if !given_roots {
                roots = platform::rom_roots();
                nibkit::paths::wait_for_cards(CARD_WAIT);
            }
            folders::make_soon(&roots, &emulators);
            games.clear();
            for console in Console::ALL {
                let playable = !platform::on_device()
                    || emulators.for_system(console.folder()).next().is_some();
                opts.searched[console as usize] = if playable {
                    roots.iter().map(|r| r.join(console.roms())).collect()
                } else {
                    Vec::new()
                };
                if !opts.searched[console as usize].is_empty() {
                    games.extend(rom::scan(
                        console,
                        &opts.searched[console as usize],
                        &opts.cache.join(console.known()),
                    ));
                }
            }
            rom::name_from_lists(&mut games, &emulators);
            apps = nibkit::dslot::apps(&roots);
            games.extend(rom::apps(&apps));
            settings.reload();
            back = selected
                .and_then(|(console, path)| {
                    // Its page's: a GBA game may be on the GBA DS page too.
                    games
                        .iter()
                        .position(|g| g.console == console && g.path == path)
                })
                .map(|game| ui::Back {
                    game,
                    put_away,
                    notice: None,
                });
            rescan.watch(folders(&opts));
            mark("emulator integrations refreshed");
        }
        let shelf = ui::Shelf {
            emulators: &emulators,
            emulator_dirs: &dirs.emulators,
            fonts: &fonts,
            shell: &shell,
            opts: &opts,
            power: &power,
            rescan: &rescan,
            ra: &ra,
        };
        // The windows are dropped before the game starts and made again when it exits.
        let open = match screens.take() {
            Some(s) => s,
            None => ui::open(&opts)?,
        };
        match ui::run(open, &shelf, &mut games, back, &mut stats, &mut settings)? {
            ui::Outcome::Refresh(selected) => {
                hold_last_frame(&opts);
                back = selected.map(|game| ui::Back {
                    game,
                    put_away: false,
                    notice: None,
                });
                refresh = true;
            }
            ui::Outcome::Quit => return Ok(()),
            ui::Outcome::PowerOff => {
                platform::power_off();
                return Ok(());
            }
            ui::Outcome::Restart => {
                platform::restart();
                return Ok(());
            }
            outcome @ (ui::Outcome::Launch { .. } | ui::Outcome::Resume(_)) => {
                let (i, fresh) = match outcome {
                    ui::Outcome::Launch { game, fresh } => (game, fresh),
                    ui::Outcome::Resume(game) => (game, false),
                    _ => unreachable!(),
                };
                let game = &games[i];
                let began = Instant::now();
                // The shelf's windows are gone: its last frame stays up until the game's first.
                hold_last_frame(&opts);
                // Release cached styled shells and return freed heap arenas to the OS before
                // spawning an emulator on this 1 GiB handheld.
                shell.trim();
                platform::trim_memory();
                mark("game starting");
                // Once the game has had time to take over the top display, wipe the launch text
                // ("Starting…" / "Resuming…") out of DSlot's dumb buffer so tearing down the
                // emulator's SDL window never flashes the launch overlay back on screen.
                let cleared = std::cell::Cell::new(false);
                let poll = || {
                    if !cleared.get() && began.elapsed() >= STARTED {
                        cleared.set(true);
                        clear_top_frame(&opts);
                    }
                    power.take()
                };
                let played = if game.is_app() {
                    start_app(game, &apps, poll).map(|ended| (ended, None))
                } else {
                    play(game, &emulators, &settings, &ra, poll, fresh)
                };
                // Why it came straight back, if it did: the shelf says so when it is up again.
                let (put_away, notice) = match played {
                    Ok((ended, notice)) => (ended.put_away, notice),
                    Err(e) => {
                        eprintln!("dslot: {e}");
                        (false, Some(e))
                    }
                };
                mark("game exited");
                // A player turns a screen it doesn't use off and on again before it exits; one
                // that didn't (killed, crashed, or its own slip) doesn't leave the shelf dark.
                light_both_screens();
                // Its achievements are asked about again: the game may have earned some.
                if !game.is_app() {
                    ra.played(&game.path);
                }
                // Hold clean black until the shelf's first frame again (never re-showing the
                // launch overlay or stale port help).
                clear_last_frame(&opts);
                hold_last_frame(&opts);
                // An emulator may set its own options in DSlot's settings, from its own menu.
                settings.reload();
                stats.record(&game.path, began.elapsed().as_secs());
                back = Some(ui::Back {
                    game: i,
                    put_away,
                    notice,
                });
                refresh = emulator::signature(&emulators)
                    != emulator::signature(&Emulators::load(&dirs.emulators));
                // PortMaster has been getting ports (Roms/PORTS may be new), or an app has
                // installed itself and goes by its own name now: look at everything again.
                let installs = apps
                    .iter()
                    .any(|f| rom::app_path(f) == game.path && f.app.until.is_some());
                if game.is_app() && (game.console == Console::Ports || installs) {
                    refresh = true;
                }
            }
        }
    }
}

/// Wipes the top screen's held KMS buffer to black (leaving any bottom-screen help intact).
fn clear_top_frame(opts: &ui::Opts) {
    if let Some(out) = opts
        .outputs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
    {
        out.clear_top();
    }
}

/// Wipes both held KMS buffers to black before holding them on return from a game.
fn clear_last_frame(opts: &ui::Opts) {
    if let Some(out) = opts
        .outputs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
    {
        out.clear();
    }
}

/// Puts the shelf's last frame up through DSlot's own hold on the screens, for the moment no
/// one else has them, then lets them go to whoever takes them next.
fn hold_last_frame(opts: &ui::Opts) {
    let outputs = opts.outputs.lock().unwrap_or_else(|e| e.into_inner());
    let painted = opts
        .last_frame
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some();
    if let (Some(out), true) = (outputs.as_ref(), painted) {
        if out.take() {
            if let Err(e) = out.set() {
                eprintln!("dslot: KMS: {e}");
            }
            out.release();
        }
    }
}

/// Starts `game` in its emulator and waits for it to exit, or puts it away when the power
/// menu is asked for. With it, why it stopped when it did so at once or badly (`stopped`),
/// for the shelf to show; logged here too. `fresh`: its resume point is set aside first, so
/// that it starts from the beginning.
fn play(
    game: &Game,
    emulators: &Emulators,
    settings: &Settings,
    ra: &achievements::Ra,
    put_away: impl Fn() -> bool,
    fresh: bool,
) -> Result<(Ended, Option<String>), String> {
    let emulator = launch::emulator_for(emulators, settings, game).ok_or_else(|| {
        format!(
            "no emulator for {} games here (docs/emulators.md)",
            game.console.label()
        )
    })?;
    if fresh {
        start_fresh(game, emulator);
    }
    let options = launch::options(settings, emulator, game);
    let mut launch = Launch::new(emulator, game, &options, platform::saves().as_deref())?;
    launch.rumble = settings.rumble(game.console);
    // Signed in to RetroAchievements: an emulator that earns them for this system is told where
    // the token is (never the password), and whether hardcore was chosen.
    launch
        .env
        .extend(ra.env_for(emulator, game.console.folder(), settings.hardcore_chosen()));
    let began = Instant::now();
    let ended = launch
        .run(put_away)
        .map_err(|e| format!("cannot start {}: {e}", launch.program))?;
    eprintln!(
        "dslot: {} exited with {}",
        game.path.display(),
        ended.status
    );
    let notice = stopped(&emulator.name, began.elapsed(), &ended);
    if let Some(notice) = &notice {
        eprintln!("dslot: {notice}");
    }
    Ok((ended, notice))
}

/// Sets `game`'s resume point aside (resume::set_aside), for `emulator`, which starts it, when
/// DSlot knows where that emulator keeps it. A failure is logged and the game starts anyway: it
/// resumes, as it would have.
fn start_fresh(game: &Game, emulator: &emulator::Emulator) {
    let Some(wanted) = launch::resume_point(emulator, game) else {
        eprintln!(
            "dslot: {}: no resume point DSlot knows to set aside",
            game.path.display()
        );
        return;
    };
    match resume::set_aside(&wanted) {
        Ok(moved) if moved.is_empty() => {
            eprintln!("dslot: starting fresh: {} had no resume point", game.stem)
        }
        Ok(moved) => {
            for file in moved {
                eprintln!(
                    "dslot: starting fresh: {} set aside as {}{}",
                    file.display(),
                    file.display(),
                    resume::BEFORE_FRESH
                );
            }
        }
        Err(e) => eprintln!("dslot: starting fresh: {e}"),
    }
}

/// A game is taken to have started if it ran this long.
const STARTED: std::time::Duration = std::time::Duration::from_secs(2);

/// What to tell the player when `emulator` stopped at once, or with an error or a signal:
/// the status, and the line of its stderr that says why (launch::reason). Nothing for a game
/// played and left, or put away for the power menu.
fn stopped(emulator: &str, ran: std::time::Duration, ended: &Ended) -> Option<String> {
    use std::os::unix::process::ExitStatusExt;
    let at_once = ran < STARTED;
    if ended.put_away || (!at_once && ended.status.success()) {
        return None;
    }
    let status = match (ended.status.code(), ended.status.signal()) {
        (Some(code), _) => format!("exit {code}"),
        (None, Some(signal)) => format!("signal {signal}"),
        (None, None) => "no status".to_owned(),
    };
    let when = if at_once { " at once" } else { "" };
    Some(match launch::reason(&ended.stderr) {
        Some(why) => format!("{emulator} stopped{when} ({status}): {why}"),
        None => format!("{emulator} stopped{when} ({status})"),
    })
}

/// Starts an app from Roms/APPS and waits for it to exit, or puts it away for the power menu.
fn start_app(
    game: &Game,
    apps: &[nibkit::dslot::Found],
    put_away: impl Fn() -> bool,
) -> Result<Ended, String> {
    let found = apps
        .iter()
        .find(|f| rom::app_path(f) == game.path)
        .ok_or("the app has gone")?;
    let launch = Launch::app(found)?;
    let ended = launch
        .run(put_away)
        .map_err(|e| format!("cannot start {}: {e}", launch.program))?;
    eprintln!("dslot: {} exited with {}", found.app.name, ended.status);
    Ok(ended)
}

/// `dslot --launch ROM`: one game, as the shelf would start it, then DSlot's exit status is
/// the emulator's. Its play time is not counted.
fn launch_one(rom: &Path, dirs: &platform::Dirs) -> Result<(), String> {
    let game =
        rom::read_one(rom).ok_or_else(|| format!("{}: not a ROM DSlot knows", rom.display()))?;
    let emulators = Emulators::load(&dirs.emulators);
    let settings = Settings::load(
        dirs.settings.clone(),
        &dirs.legacy,
        std::slice::from_ref(&game),
        &emulators,
    );
    let power = nibkit::power::watch();
    let (ended, _) = play(
        &game,
        &emulators,
        &settings,
        &achievements::Ra::new(dirs.achievements.clone(), &dirs.cache),
        || power.take(),
        false,
    )?;
    std::process::exit(ended.status.code().unwrap_or(1));
}

/// Returns once something is mounted at `dir`, or after three seconds.
/// How long to give a games card that is in its slot to be mounted (nibkit's
/// `wait_for_cards`): udev and systemd take well under a second.
const CARD_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

fn wait_for_mount(dir: &str) {
    for _ in 0..300 {
        let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
        if mounts.lines().any(|l| l.split(' ').nth(1) == Some(dir)) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
