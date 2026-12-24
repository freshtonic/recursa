# Using the tree

You have a tree. This chapter is about what comes with it.

## Two ways to hold it

`parse_spanned` returns a `Parsed<Script>`. It holds your tree, and it also remembers where
everything was in the source.

- Keep the `Parsed` while you still care about the source: to print with comments, or to
  point at a mistake.
- Call `into_ast()` when you want only the tree. The positions and comments are left
  behind.

You can't change the tree inside a `Parsed`, because the positions would then be wrong.
Take it out first.

Token text is borrowed from the source, so the source string has to live as long as the
tree does.

## Choose your extras

Your types get the parse methods and nothing more, unless you ask. Ask in `derives(…)` on
the grammar:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:grammar}}
```

| Name | What you get |
|---|---|
| `Debug`, `Clone`, `PartialEq`, … | The usual ones |
| `Pretty` | A printer that turns the tree back into source |
| `Visit`, `VisitMut` | A way to walk the tree without writing the walk |
| `Arbitrary` | Random trees, for tests. Needs the `arbitrary` feature |
| `Serialize`, `Deserialize` | Serde support. Needs the `serde` feature |
| `Requires` | Which version of your language a value needs |

To leave one out for a single type, put `#[omit(Clone)]` on it. To add one, use
`#[node(derive(Clone))]`. An ordinary `#[derive(…)]` also works, for anybody else's traits.

## Walk it

For one level, use `match`. For "every name, wherever it is", use a visitor:

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:visitor}}
```

You name the types you want in `dispatch`, and write a `Visitor` for each. Everything else
is walked past on your behalf. `enter` runs on the way down, and there is an `exit` for the
way back up. Return `Break` to stop early.

`error = ()` says that this visitor has no errors of its own to report.

## Print it

`Pretty` gives you two printers, and the difference is worth knowing:

| Method | Comments | Use it for |
|---|---|---|
| `render()` | Dropped | Trees that you built or changed |
| `try_render()` | Kept | Formatting source that somebody wrote |

The `try_` is there because a comment sometimes has nowhere to go. In that case you get an
error and not a file with a comment missing.

Both have a `_with` version that takes a `PrettyConfig`, for the width and the indent.
[How do I…?](how-do-i.md#control-where-lines-break) shows how to steer the line breaks.

## Look at it

Turn on the `diagrams` setting and `cargo doc` draws a railroad diagram for every type. It
is the quickest way to find out what you actually wrote:

![Railroad diagram of an announcement: the word announce, a message, an optional word please, an optional word twice, and a semicolon](assets/railroad-announce.svg)

That's the guide. From here, [How do I…?](how-do-i.md) has answers to particular questions.
