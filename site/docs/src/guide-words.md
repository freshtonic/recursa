# Words and gaps

This guide builds on [Getting started](getting-started.md). Its example is a small language
for running a signal box:

```text
{{#include ../../../examples/signalbox/morning.box}}
```

It has names, sums, comments and an announcement nobody will hear properly. The
[whole crate](https://github.com/freshtonic/recursa/tree/main/examples/signalbox) is in the
repository, and CI compiles and tests it.

Before Recursa can see a tree, it has to see words. That is the job of `tokens!`, plus a
few patterns that live next to the fields that use them.

## Fixed words and marks

`keywords` and `punctuation` hold text that never changes:

```rust,ignore
keywords {
    LET => "let",
    SIGNAL => "signal",
}
punctuation {
    EQUALS => "=", spacing = around,
    SEMICOLON => ";",
}
```

The name on the left is what the rest of the grammar uses. The `spacing` part is a note
for the pretty printer, and it changes nothing about parsing.

Whether `signal`, `SIGNAL` and `Signal` are the same word is a setting on the grammar:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:grammar}}
```

`keyword_matching` is either `ascii_insensitive` or `sensitive`. It is about keywords
only. A name keeps whatever capitals its author gave it.

## Text that matters

A name or a number is different every time, so you give it a pattern and keep the text:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:content}}
```

`Digits` and `NameText` are new token types, and this is where they are declared. Both
have a `text()` method that returns the characters from the source.

You may have noticed that `signal` also matches the pattern for a name. The rules for a
tie are short:

1. The longest match wins, so `signalman` is a name.
2. At equal length, an exact fixed word beats a pattern, so `signal` is a keyword.
3. If two patterns still tie, the one with the higher `priority` wins.

Where you wrote them in the file has no vote.

## Gaps

Spaces and comments go between tokens. There are two ways to declare them.

`ignore` throws them away. The timetable did that, and it is the right choice if you only
want the tree.

`trivia` keeps them, off to one side. The parser never sees them, but the pretty printer
can put comments back:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../examples/signalbox/src/grammar.rs:trivia}}
}
```

`#[comment(line)]` and `#[comment(block)]` tell the printer which gaps are comments. The
rest is whitespace, and it will be replaced.

## When a pattern isn't enough

A regular expression can't count, so it can't find the end of `/* one /* two */ */`.
`nested` can. It is one of five matchers for jobs like that:

| Matcher | Good for |
|---|---|
| `nested` | Regions that can contain themselves, such as block comments |
| `same_delimiter` | Regions that end with the mark they started with, such as `$tag$ … $tag$` |
| `next_exclusion` | A match that must not be followed by certain characters, such as `12abc` |
| `operator_run` | Runs of operator characters, as in PostgreSQL |
| `physical_line` | A line with a special start, such as `\copy` |

You use one inside `trivia` or `ignore`, or in a `matchers` section if it makes a token
you want to keep. The [grammar reference](https://github.com/freshtonic/recursa/blob/main/recursa/README.md)
has the arguments of each.

Next: [Shapes](guide-shapes.md), where the words become a tree.
