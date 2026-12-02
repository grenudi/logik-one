# AGENTS.md - logik-one

**Owner**: `logik-one-builder` - the role that keeps this repository, whichever session holds it.

Hegel's Wissenschaft der Logik written down as Rust: each notion a type, each relation a function named in his
words, every wording checked against the German text in `text/`. The notions and relations live in `src/` and
nowhere else; `GANG.md` and the tables are what the program prints.

| To know | Ask |
|---|---|
| what a notion comes from and passes into | `cargo run -q -- was NOTION` |
| the way to a notion from Seyn | `cargo run -q -- weg NOTION` |
| the whole so far | `cargo run -q` , or read [GANG.md](GANG.md) |
| what is decided, what is next, the author's words | the tad base in `knowledge-base/`: [knowledge-base/AGENTS.md](knowledge-base/AGENTS.md) (`tad q next`, `tad q about`) |

Adding to the Logic: read the stretch of the text in the original first; declare its notions with `bestimmungen!`
and its steps with `gang!` in a module of their own (a step is declared in the module of the notion it arrives
at); extend `der_gang` in `src/main.rs`; quote wordings exactly as printed. Then `cargo fmt`, `cargo clippy
--all-targets -- -D warnings`, `cargo test`, `cargo run -q -- seite > GANG.md`, record with `ikb`, land with `land`.
