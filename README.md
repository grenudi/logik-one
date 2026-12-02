# logik-one

**Hegel's *Wissenschaft der Logik*, written down as Rust.** Each notion is a type. Each relation between notions
is a function, named in Hegel's own words, from the notions it starts from to the notion it arrives at. A notion's
value can only be made by a step declared for it, so nothing can be used before the step that reaches it: the
order of the derivation is what the compiler checks. Every notion and every relation carries the place in the work
where it is said and the wording there, and the tests look each wording up in the German text.

```rust
let seyn = Seyn::anfang();
let nichts = das_seyn_das_unbestimmte_unmittelbare_ist_in_der_that_nichts(seyn);
let werden = die_wahrheit_des_seyns_und_des_nichts_ist_das_werden((seyn, nichts));
```

## How far it is

The whole work, from *Seyn* to the absolute Idee, which goes back into *Seyn* and lets itself go as
*Natur*: 194 notions, 200 relations. The doctrine of Being and the doctrine of Essence were read line by
line in the main text (without the Anmerkungen). The doctrine of the Concept is written at the level of
its main notions: its first chapter was read whole, the rest at the opening and close of each part, the forms
of judgment and syllogism are notions; definition, division and theorem are named but not yet notions. The whole of
it as one page, diagram and tables: [GANG.md](GANG.md). The rest of the work is on the backlog
(`tad q next`).

## Use it

```
cargo run                  # walk the derivation, step by step, in Hegel's words
cargo run -- was Etwas     # what a notion comes from and what it passes into
cargo run -- weg Grenze    # the steps by which a notion is reached from Seyn
cargo run -- tabelle       # notions and relations as Markdown tables
cargo run -- mermaid       # the relations as a diagram
cargo run -- daten         # notions and relations as data, one JSON object per line
cargo test                 # every wording stands in the text; every notion is reached from Seyn
```

## What compiling proves, and what it does not

It proves the bookkeeping: no notion is used before it is reached, every step names where it starts and arrives,
every quoted wording stands in the text as printed. It does not prove that Hegel's arguments hold, and the choice
of which sentence states a relation is a reader's judgment - each is there to be checked against its place.

## Map

| Here | What it is |
|---|---|
| `src/lib.rs` | the vocabulary: what a notion and a relation are, the kinds of relation, the two macros that declare them |
| `src/seyn.rs`, `src/daseyn.rs`, `src/fuersichseyn.rs`, `src/quantitaet.rs` | the Logic itself, one module per stretch of the text |
| `src/main.rs` | the derivation as a chain of calls, and the questions it answers |
| `tests/am_text.rs` | the checks against the German text |
| `text/` | the German text, both volumes, as downloaded from Project Gutenberg (ebooks 6729 and 6834) |
| `GANG.md` | the notions and relations as a page, printed by the program (`cargo run -- seite > GANG.md`) |
| `knowledge-base/` | what was decided and learned about writing it down, and the author's words: a tad base ([how to ask](knowledge-base/AGENTS.md)) |

Type and function names are the text's own German, in the spelling of the edition (*Seyn*, *Daseyn*); today's
spelling and an English word are carried with each notion.

## Licence

What is written here is 0BSD: [LICENSE](LICENSE). The files in `text/` are Hegel's work as distributed by Project
Gutenberg, kept whole with the Project Gutenberg licence text inside them.
