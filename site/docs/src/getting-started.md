# Getting started

The parser in this tutorial reads a small agenda format:

```text
meeting 09:15 with Priya about Budget, Hiring;
meeting 10:30 with Sam;
```

When it's finished, the program prints a summary of each meeting:

```text
09:15 with Priya, 2 topics
10:30 with Sam, 0 topics
```

You need Rust 1.88 or newer.

## 1. Add the crates

Your program uses the `recursa` crate. Your build script uses `recursa-codegen` to generate the
lexer and parser.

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

Then declare the keywords and punctuation, with a name for each one:

```rust,ignore
{{#include ../../../examples/agenda/src/grammar.rs:tokens}}
```

`ignore` is a pattern for the text to skip between tokens, which is whitespace here.

## 4. Declare the tree

Write the types that you want the parser to return:

```rust,ignore
{{#include ../../../examples/agenda/src/grammar.rs:nodes}}
```

In `Meeting`:

- `#[prefix(MEETING)]` and `#[suffix(SEMICOLON)]` put a token before the struct's fields and one after
  them. The keyword and the semicolon must be in the source, but they aren't stored.
- `#[lex(pattern = "…")]` declares a token whose text you want to keep. `starts` holds
  the text that matched.
- `#[prefix(WITH)]` puts a token before one field.
- `Option<Topics>` makes the topics optional, together with the word `about`, which belongs to
  `Topics`.

In `Topics`, `one_or_many!(Word)` is a list with at least one item, so `about;` with no topics is a
syntax error. `#[sep(COMMA)]` is the token between items.

Recursa can also [draw a diagram](how-to/diagrams.md) of each node in your Rustdoc. This is the one
for `Meeting`:

![Railroad diagram of a meeting: the word meeting, a time, the word with, a name, an optional list of topics, and a semicolon](assets/railroad-meeting.svg)

## 5. Parse some text

The generator adds a `lex` function to your module and parse methods to your types. Put
this in `src/main.rs`:

```rust,ignore
mod grammar;

{{#include ../../../examples/agenda/src/lib.rs:parse}}
```

The function returns an error if the lexer finds text that isn't a token, or the parser finds a
token that isn't allowed at that point. The last check is for text after the end of a valid
agenda, because the parser stops there without an error.

## 6. Use the result

The parser returns your own types, so you can use the fields directly:

```rust,ignore
{{#include ../../../examples/agenda/src/main.rs:body}}
```

```console
$ cargo run
09:15 with Priya, 2 topics
10:30 with Sam, 0 topics
```

The compiler may warn about unused imports. They are in the generated code, which contains some
imports that a small grammar doesn't use.

## Next steps

The [guide](guide/index.md) covers each part of a grammar in more detail, with a larger example.
There are also complete grammars for
[JSON](https://github.com/freshtonic/recursa/tree/main/examples/json) and
[arithmetic expressions](https://github.com/freshtonic/recursa/tree/main/examples/expressions) in
the repository.
