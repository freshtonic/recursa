# Getting started

We're going to parse a train timetable:

```text
train 09:15 to Newcastle via Hornsby, Gosford;
train 10:02 to Bondi;
```

There is no train to Bondi. This is a syntax tutorial, and Recursa checks syntax.

You need Rust 1.88 or newer.

## Add the crates

Recursa comes in two halves. `recursa` runs in your program. `recursa-codegen` runs
while your program builds, then goes home.

```console
cargo new timetable
cd timetable
cargo add recursa
cargo add --build recursa-codegen
```

## Point the build script at your grammar

Put this in `build.rs`, next to `Cargo.toml`:

```rust,ignore
{{#include ../../../examples/timetable/build.rs}}
```

## Say what the words are

Everything from here goes in `src/grammar.rs`. First, tell Recursa which module it is
looking at:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
}
```

Then list the fixed words and marks. Each one gets a name, and the rest of the grammar
uses that name:

```rust,ignore
{{#include ../../../examples/timetable/src/grammar.rs:tokens}}
```

`ignore` is the text between tokens that nobody needs to hear about.

## Describe the tree

Now the good part. Write the types you want to end up with:

```rust,ignore
{{#include ../../../examples/timetable/src/grammar.rs:nodes}}
```

Read `Train` slowly and you have most of Recursa:

- `#[tok(TRAIN, this, SEMICOLON)]` puts syntax around the struct. `this` marks where
  the struct's own fields go. The word `train` and the semicolon are checked and then
  dropped.
- `#[lex(pattern = "…")]` declares a token whose text matters. `departs` keeps the
  characters it matched.
- `#[tok(TO, this)]` does the same job for a single field.
- `Option<Via>` means the part may be missing. In that case nothing in it is needed,
  including the word `via`.

In `Via`, `one_or_many!(Station)` is a list that can't be empty, and `#[sep(COMMA)]`
says what goes between the items. So `via;` with no stations is an error, and you never
have to write the check.

Here is the same `Train`, as the diagram Recursa draws for it:

![Railroad diagram of a train: the word train, a time, the word to, a station, an optional list of stations, and a semicolon](assets/railroad-train.svg)

## Parse it

Generation adds `lex` to your module and parse methods to your types. This goes in
`src/main.rs`:

```rust,ignore
mod grammar;

{{#include ../../../examples/timetable/src/lib.rs:parse}}
```

There are three ways for text to disappoint you, and the function checks each one. The
lexer may meet characters that aren't a token. The parser may meet a token it can't use.
Or a perfectly good timetable may be followed by something else.

## Use it

What you get back is your own types, so there is nothing new to learn:

```rust,ignore
{{#include ../../../examples/timetable/src/main.rs:body}}
```

```console
$ cargo run
09:15 to Newcastle, 2 stops on the way
10:02 to Bondi, 0 stops on the way
```

The compiler may also warn about unused imports in the generated code. They are
harmless, and mean only that you aren't using every part of the lexer yet.

## Where next

- The [guide](guide-words.md) goes through all of this properly, with a bigger example.
- The [expressions example](https://github.com/freshtonic/recursa/tree/main/examples/expressions)
  adds operators and precedence.
- The [JSON example](https://github.com/freshtonic/recursa/tree/main/examples/json) adds
  types that contain themselves.
- [How it works](how-it-works.md) explains what the build just did.
