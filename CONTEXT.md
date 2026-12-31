# Tales of Hearts recomp

## Language

- **Edition**: one of the two Japanese releases, **Anime Movie Edition** (`CTUJ`) and **CG Movie Edition** (`CTGJ`). They differ in their movies and in their binaries; each has its own save.
- **Dump**: the player's `.nds` file of an edition, identified by SHA-1 (`config/rom.sha1`).
- **Data directory**: where `prepare` puts the dump and where saves live.
- **Lifted code**: the Rust translated from the dump by `nds-lift` at build time (`lifted` feature). Derived from the game; never committed or distributed.
- **Memory circle**: the game's save point.

## Rules

- Facts about the game live here and in `config/`; DS hardware behaviour and tools belong in `nds-core`.
- The save chip is a 64 KB EEPROM. With another size the game stops at its first boot: it cannot write its data.
