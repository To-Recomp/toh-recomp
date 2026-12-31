use std::path::PathBuf;
use toh_recomp_runtime::{default_data_dir, prepare, run, Options};

const USAGE: &str = "usage: toh-recomp prepare <dump.nds> [--data-dir DIR]
       toh-recomp [--fullscreen] [--no-audio] [--stats] [--data-dir DIR]
       toh-recomp --headless N [--dump-dir DIR] [--dump-every K] [--script keys.txt] [--data-dir DIR]";

fn main() {
    if let Err(e) = real_main() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), String> {
    let mut o = Options::default();
    let mut data_dir: Option<PathBuf> = None;
    let mut positional: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().ok_or(format!("{a} needs a value\n{USAGE}"));
        match a.as_str() {
            "--headless" => {
                o.headless = Some(
                    val()?
                        .parse()
                        .map_err(|_| "--headless N: N must be a number")?,
                )
            }
            "--dump-dir" => o.dump_dir = Some(val()?.into()),
            "--dump-every" => {
                o.dump_every = Some(
                    val()?
                        .parse()
                        .map_err(|_| "--dump-every K: K must be a number")?,
                )
            }
            "--script" => o.script = Some(val()?.into()),
            "--data-dir" => data_dir = Some(val()?.into()),
            "--fullscreen" => o.fullscreen = true,
            "--no-audio" => o.no_audio = true,
            "--stats" => o.stats = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            s if s.starts_with("--") => return Err(format!("unknown option {s}\n{USAGE}")),
            _ => positional.push(a),
        }
    }
    let data_dir = match data_dir {
        Some(d) => d,
        None => default_data_dir()?,
    };
    match positional.as_slice() {
        [] => run(&data_dir, o),
        [cmd, rom] if cmd == "prepare" => {
            let dump = prepare(rom.as_ref(), &data_dir)?;
            println!("prepared {} in {}", dump.name, data_dir.display());
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}
