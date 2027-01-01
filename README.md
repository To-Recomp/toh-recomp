# toh-recomp

Static recompilation of **Tales of Hearts** (Nintendo DS, Japan, 2008) as a native PC program. Bring your own dump.

The DS hardware comes from [nds-core](https://github.com/To-Recomp/nds-core). The game's ARM9 and ARM7 code, overlays
included, is translated to Rust from your own dump when you build with the `lifted` feature; without it the same program
runs the game on nds-core's interpreter. Code that the lifter did not find runs on the interpreter.

## Supported dumps

| Release | Game code | SHA-1 |
|---|---|---|
| Tales of Hearts - Anime Movie Edition (Japan) | `CTUJ` | `1b56bdb46f7a241381dfebbe5628fa95c936c1cf` |
| Tales of Hearts - CG Movie Edition (Japan) | `CTGJ` | `b0e81f4b3c13e48052df3af3344a317cc04399df` |

## Play

```sh
cargo run --release -- prepare "/path/to/Tales of Hearts - Anime Movie Edition (Japan).nds"
cargo run --release
```

`prepare` checks the dump and copies it into the data directory (`~/.local/share/toh-recomp`, `%APPDATA%\toh-recomp`);
the game then runs without the original file. Saves are written there too, one per edition (`CTUJ.sav`, `CTGJ.sav`).
`--data-dir DIR` uses another directory.

## Recompiled build

```sh
cp config/local.example.toml config/local.toml   # then point it at your dump
cargo run --release --features lifted
```

The first build takes a few minutes and several GB of memory. The translated code is derived from the game: it stays in
`target/` and must never be committed or shared. The translation follows the dump named at build time; with the other
edition, the parts that differ run on the interpreter.

## Controls

| Keyboard | Gamepad (Xbox letters) | DS |
|---|---|---|
| Arrows | D-pad, left stick | D-pad |
| `Z` / `X` | A / B | A / B |
| `S` / `A` | Y / X | X / Y |
| `Q` / `W` | LB / RB | L / R |
| `Enter` / right `Shift` | Start / Select | Start / Select |
| Mouse on the lower screen | Right stick, LT to press | Stylus |

## Status

With the Anime Movie Edition on Linux: boot, opening movie, title, new game, the story up to the town of Kyunos (Seaple
village, the cape shrine, Kohaku's Spir Maze), the menu, saving and loading. Battles: tutorial fights, maze and road
encounters with Sing alone (attacks, artes, guard, target switch, pause, battle menu, using an item, results, learning a
skill, game over). The boot and title music matches DeSmuME; the window holds 60 fps and a gamepad drives the title and
new game. The CG Movie Edition plays up to the first tutorial battle, won. On Windows: tests, and a replayed battle with
the same frame as Linux. Long battles were kept alive by writing Sing's HP. **Not checked:** battles with companions,
bosses, anything past Kyunos, a battle played with a gamepad, battle audio against a reference, a physical gamepad.

## Legal

This repository holds code and file hashes. It holds no ROM, no game code and no game data, and no decryption code. Not
affiliated with or endorsed by Bandai Namco or Nintendo.

## AI assistance

This project is developed with the help of AI coding assistants. A large part of the code, tests, documentation and
issues is written by AI agents; the maintainer directs the work and reviews it. Check what matters to you before relying
on it.

License: GPL v3 (`LICENSE`). Contributions: `CONTRIBUTING.md`.
