# Getting started

This page builds a parser for a small agenda format:

```text
meeting 09:15 with Priya about Budget, Hiring;
meeting 10:30 with Sam;
```

You need Rust 1.88 or newer.

## 1. Add the crates

Recursa has two crates. Your program uses `recursa`. Your build script uses
`recursa-codegen` to generate the lexer and parser.

```console
cargo new agenda
cd agenda
cargo add recursa
cargo add --build recursa-codegen
```

## 2. Write the build script

Create `build.rs` next to `Cargo.toml`. It tells the generator which file holds the grammar:

```rust,ignore
{{#include ../../../examples/agenda/build.rs}}
```

## 3. Declare the grammar and its tokens

The next two steps go in `src/grammar.rs`. Start with the module path and one setting:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
}
```

Then declare the fixed keywords and punctuation. Each one has a name, and the rest of the
grammar uses that name:

```rust,ignore
{{#include ../../../examples/agenda/src/grammar.rs:tokens}}
```

`ignore` is a pattern for the text between tokens. Here it is whitespace.

## 4. Declare the tree

Write the types that you want the parser to return:

```rust,ignore
{{#include ../../../examples/agenda/src/grammar.rs:nodes}}
```

In `Meeting`:

- `#[tok(MEETING, this, SEMICOLON)]` puts tokens around the struct. `this` stands for the
  struct's own fields. The keyword and the semicolon must be present, but they aren't
  stored.
- `#[lex(pattern = "…")]` declares a token whose text you want to keep. `starts` holds
  the text that matched.
- `#[tok(WITH, this)]` puts a token before one field.
- `Option<Topics>` is optional. If the topics are missing, the word `about` must be
  missing too, because it belongs to `Topics`.

In `Topics`, `one_or_many!(Word)` is a list with at least one item, and `#[sep(COMMA)]` is
the token between items. `about;` with no topics is a syntax error.

Recursa can draw a diagram of each node in your Rustdoc. This is the one for `Meeting`. To turn
them on, see [Draw railroad diagrams](how-to/diagrams.md).

![Railroad diagram of a meeting: the word meeting, a time, the word with, a name, an optional list of topics, and a semicolon](assets/railroad-meeting.svg)

## 5. Parse some text

The generator adds a `lex` function to your module and parse methods to your types. Put
this in `src/main.rs`:

```rust,ignore
mod grammar;

{{#include ../../../examples/agenda/src/lib.rs:parse}}
```

The function checks for three kinds of error:

- The lexer found text that isn't a token.
- The parser found a token that isn't allowed at that point.
- The agenda was valid, but there is more text after it.

## 6. Use the result

The result is made of your own types:

```rust,ignore
{{#include ../../../examples/agenda/src/main.rs:body}}
```

```console
$ cargo run
09:15 with Priya, 2 topics
10:30 with Sam, 0 topics
```

The compiler may warn about unused imports in the generated code. You can ignore those
warnings.

## Next steps

- Read the [guide](guide/index.md), which covers each part of a grammar in more detail.
- See the [JSON](https://github.com/freshtonic/recursa/tree/main/examples/json) and
  [expressions](https://github.com/freshtonic/recursa/tree/main/examples/expressions)
  examples.
