<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-12-02-notions-are-types-relations-are-functions"></a>
### 2026-12-02-notions-are-types-relations-are-functions

Date
: 2026-12-02

Brief
: Each notion is a type nobody outside its module can make; each relation is a function to it, named in Hegel's words, carrying place and wording; the tables are the program's output

Decision
: The Logic is written as a Rust crate, logik. A notion is a type with a private field, declared by the macro bestimmungen! with its printed name, today's spelling, an English word, its place in the work and Hegel's wording there. A relation is a function from the notion or notions it starts from to the notion it arrives at, declared by the macro gang! with its kind (an enum whose variants are named by the words Hegel uses: ist übergegangen in, Wahrheit von, Moment von, hebt sich auf zu ...), its place and wording; the function's name is the relation said in his words. Because a notion's value can only be made by a step declared in its own module, a notion cannot be used before the step that arrives at it: the order of the derivation is checked by the compiler. Each macro also yields the rows (BESTIMMUNGEN, BEZIEHUNGEN), so the binary walks the derivation, prints the tables and a diagram, and answers what a notion comes from, what it passes into, and the way to it from Seyn. Tests hold every wording against the German text in text/, and check that every notion is reached from Seyn. The Rust source is the one place the notions and relations are written; tables and pages are its renderings.

Why
: The author, 2026-12-02 (turn 2026-12-02-the-logic-as-rust): take all notions from the original, place their relations in a table, or represent them in Rust as relations between functions with long composed names, the German names conveyed, the code reading and showing relations and compiling and running. One source, renderings from it: the direction of one-research (decision 2026-12-02-one-is-the-join-among-owners).

Rejected
: A table as the source with Rust generated from it: the author wants the code itself to read as the relations, and a generated file is read by nobody. Traits only (impl GehtÜberIn<Nichts> for Seyn), as first sketched: they state a relation but cannot be run, and give no order; functions do both, and the kind of relation is kept as data beside them. Modern spelling for the type names (Sein, Dasein): the names are the text's own (Seyn, Daseyn), with today's spelling carried as data. Claiming the compiler proves the Logic: it proves the bookkeeping - nothing used before it is reached, every step with its place - not the arguments. English names for the types: the German is the original and Rust takes it.

About
: die-darstellung

Scope
: logik-one
