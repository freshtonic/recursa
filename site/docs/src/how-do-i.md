# How do I…?

Short answers, in no particular order. The code comes from the
[signalbox example](https://github.com/freshtonic/recursa/tree/main/examples/signalbox),
which CI compiles and tests, unless a recipe says otherwise.

## Ignore upper and lower case

Set it on the grammar. It covers every keyword:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = ascii_insensitive,
}
```

Now `SIGNAL`, `signal` and `SiGnAl` all work, and you may judge people for the last one.

## Allow comments, even nested ones

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../examples/signalbox/src/grammar.rs:trivia}}
}
```

If you don't need the comments again, put the same patterns in `ignore` and leave out the
`#[comment(…)]` attributes. [Words and gaps](guide-words.md#gaps) explains the difference.

## Set operator precedence

List the levels, loosest first:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../examples/signalbox/src/grammar.rs:precedence}}
}
```

[Operators](guide-operators.md) has the enum that goes with it, and explains `NEGATIVE`.

## Accept an optional word

It depends on whether you care that the word was there.

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:optional}}
```

- `optional(PLEASE)` accepts the word and forgets it. There is no field, because manners
  don't change the announcement.
- `#[presence(TWICE)]` on a `bool` remembers it.

Either can hold several tokens, and then it is all of them or none of them.

## Refuse a bad combination

Some mistakes have perfectly good grammar. A signal can be `steady` and it can be
`flashing`, but not both. Say so on the enum:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:reject}}
```

Any list of `Lamp` now checks this while it parses. The error carries your message and
points at the second lamp:

```text
1:39: a signal can't be steady and flashing at once
```

`cite` is required. It is where you write down who made this rule, for whoever asks later.

There are [more kinds of rule](https://github.com/freshtonic/recursa/blob/main/docs/declared-rejections.md),
such as "at most one of these".

## Write good error messages

You get the position, the tokens that would have worked, and your own message if a
`#[reject]` rule fired. Put them together however you like:

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:errors}}
```

```text
1:13: expected `at`
2:9: expected `(` or `-` or a name or a number
```

`friendly` is there because Recursa names tokens for grammar authors. A keyword arrives as
`fixed:AT`, and a pattern arrives as the pattern. Your users deserve better.

## Format source and keep the comments

Print the `Parsed` value with one of the `try_render` methods. This works if the comments
are declared in `trivia`.

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:format}}
```

Before:

```text
{{#include ../../../examples/signalbox/morning.box}}
```

After:

```text
{{#include ../../../examples/signalbox/morning.formatted.box}}
```

## Control where lines break

Put `#[pretty(…)]` on a field, a variant or a type. This is on the list of lamps above:

```rust,ignore
#[pretty(group = consistent, indent, break_before = soft)]
```

- `group = consistent` means that this list goes on one line, or every item gets its own.
- `indent` moves the broken lines in by one level.
- `break_before = soft` allows a break before the first item, if the list doesn't fit.

With `pretty(breaks = hinted)` on the grammar, lines break only at places like this one and
between the items of a list. The default, `any`, may break between any two tokens.

[Pretty layout](https://github.com/freshtonic/recursa/blob/main/docs/pretty-layout.md) has
every hint.

## Find every name in a tree

Use a visitor:

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:visitor}}
```

In `dispatch`, write the type with its module, as in `grammar::Name<'static>`. The derive
uses that path to find the generated code. The `'static` is only a placeholder.

## Change a tree

The same idea, with `VisitMut`. To make a new token, call its `new`:

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:visitor_mut}}
```

Take the tree out with `into_ast()` before you change it. To print it afterwards, wrap it
in `Parsed::synthetic(tree)` and call `render()`. The comments don't come along, because
their positions belonged to the old source.

## Test with random input

Add `Arbitrary` to `derives(…)`, turn on Recursa's `arbitrary` feature, and add the
`arbitrary` crate to your dev dependencies. Then print random trees and check that they
parse:

```rust,ignore
{{#include ../../../examples/signalbox/tests/recipes.rs:samples}}
```

If this fails, your grammar can print something it can't read. It is better to hear that
from a test. A property testing or fuzzing crate can supply the bytes instead.

## Draw railroad diagrams

Turn on the `diagrams` feature for both crates, and add `diagrams` to the grammar:

```console
cargo add recursa --features diagrams
cargo add --build recursa-codegen --features diagrams
```

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    diagrams,
}
```

Then run `cargo doc --open`. If your grammar module is private, add
`--document-private-items`.

## Settle a conflict

This one isn't in the signalbox, because the signalbox builds. If you leave out the
precedence of `+`, you get something like this:

```text
error[RCA0400] analysis at src/grammar.rs: shift/reduce conflict in state 7 on
lookahead `PLUS`; declare a precedence level for the lookahead token, or add
`#[parse(prec = NAME)]` to the rule that reduces
```

It means that after `1 + 2`, with another `+` coming up, there are two ways to go on. The
`evidence` lines below the message show both. Then:

1. **If it is about operators,** [declare their precedence](#set-operator-precedence).
2. **If two rules start or end the same way,** change them so that the next token decides.
   Moving the shared part into one struct is often enough.
3. **If one keyword changes meaning because of the word after it,** use a
   [lookahead filter](https://github.com/freshtonic/recursa/blob/main/docs/table-driven-parsing.md#lookahead-filters).
4. **If you know which way is right,** name the conflict and the winner with
   [`#[parse(lr_conflict(…))]`](reference.md#attributes).

## Support several versions of a language

List the versions on the grammar and mark what each one added. This recipe isn't in the
signalbox either:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    configurations(v1, v2 = feature("since-v2")),
    derives(Requires),
}

recursa::ast_node! {
    pub enum Filter {
        Plain(PlainFilter),
        #[config(since = v2)]
        Nearby(NearbyFilter),
    }
}
```

Each version after the first is a Cargo feature. With `Requires`, a parsed value can also
tell you the oldest version that accepts it.
[Build configurations](https://github.com/freshtonic/recursa/blob/main/docs/configuration-requirements.md)
has the details.
