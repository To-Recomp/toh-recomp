//! Tales of Hearts (Nintendo DS) on nds-core: `prepare` imports the player's own dump into the data directory, `run` boots
//! it, with the statically recompiled code attached when built with the `lifted` feature (interpreter otherwise).
use nds::bus::cart::SaveType;
use std::path::{Path, PathBuf};

mod dumps;

pub use dumps::{Dump, DUMPS};

#[cfg(feature = "lifted")]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/gen/lifted.rs"));
}

/// The backup chip of both editions: 64 KB EEPROM. The game rejects any other size at first boot ("could not write the
/// data"), and the engine cannot guess it without an existing save.
const SAVE_TYPE: SaveType = SaveType::Eeprom64K;

/// The imported dump inside the data directory.
const GAME_FILE: &str = "game.nds";

/// Run options (CLI flags of the `toh-recomp` binary).
#[derive(Default)]
pub struct Options {
    /// `Some(n)`: run n frames without a window.
    pub headless: Option<u64>,
    pub dump_dir: Option<PathBuf>,
    pub dump_every: Option<u64>,
    pub script: Option<PathBuf>,
    pub fullscreen: bool,
    pub no_audio: bool,
    pub stats: bool,
}

/// Where the imported game and its saves live: `%APPDATA%\toh-recomp`, or `$XDG_DATA_HOME/toh-recomp`
/// (`~/.local/share/toh-recomp`).
pub fn default_data_dir() -> Result<PathBuf, String> {
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        env("APPDATA")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))
    };
    base.map(|b| b.join("toh-recomp"))
        .ok_or_else(|| "no home directory; pass --data-dir".into())
}

fn read_dump(path: &Path) -> Result<(Vec<u8>, &'static Dump), String> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let dump = dumps::identify(&data).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((data, dump))
}

/// Verifies `rom` and copies it into `data_dir`; the game then runs without the original file. `rom` is only read.
pub fn prepare(rom: &Path, data_dir: &Path) -> Result<&'static Dump, String> {
    let (data, dump) = read_dump(rom)?;
    std::fs::create_dir_all(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    let dest = data_dir.join(GAME_FILE);
    let tmp = data_dir.join("game.nds.tmp");
    std::fs::write(&tmp, &data)
        .and_then(|_| std::fs::rename(&tmp, &dest))
        .map_err(|e| format!("{}: {e}", dest.display()))?;
    Ok(dump)
}

/// Boots the prepared game (windowed or headless per `opts`).
pub fn run(data_dir: &Path, opts: Options) -> Result<(), String> {
    let game = data_dir.join(GAME_FILE);
    if !game.exists() {
        return Err(format!(
            "{} not found: run `toh-recomp prepare <your dump.nds>` first",
            game.display()
        ));
    }
    let (data, dump) = read_dump(&game)?;
    // One save per edition: they are different programs.
    let save = data_dir.join(format!("{}.sav", dump.code));
    let existing = match std::fs::read(&save) {
        Ok(d) => Some(d),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        // Never boot over a save that exists but cannot be read: the game would initialise and overwrite it.
        Err(e) => return Err(format!("{}: {e}", save.display())),
    };
    #[allow(unused_mut)]
    let mut nds = nds::Nds::with_save_type(data, existing, SAVE_TYPE);
    #[cfg(feature = "lifted")]
    {
        eprintln!("code: recompiled ({})", env!("LIFT_REPORT"));
        nds.set_code_provider(Box::new(generated::Lifted::default()));
    }
    #[cfg(not(feature = "lifted"))]
    eprintln!("code: interpreter");
    if let Some(frames) = opts.headless {
        let s = nds_frontend::run_headless(
            nds,
            nds_frontend::HeadlessOpts {
                frames,
                dump_every: opts.dump_every,
                dump_dir: opts.dump_dir,
                script: opts.script,
                stats: opts.stats,
                save_path: Some(save),
                ..Default::default()
            },
        )?;
        eprintln!(
            "headless: {} frames, fb {:016x}, audio {:016x}",
            s.frames, s.fb_hash, s.audio_hash
        );
        Ok(())
    } else {
        nds_frontend::run_windowed(
            nds,
            nds_frontend::WindowOpts {
                title: "Tales of Hearts".into(),
                save_path: Some(save),
                fullscreen: opts.fullscreen,
                no_audio: opts.no_audio,
                stats: opts.stats,
                plain_pad: true,
                ..Default::default()
            },
        )
    }
}
