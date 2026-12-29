# Operators

An expression is an ordinary enum. Each operator is a variant with an operand on one or
both sides:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:expr}}
```

`Add` starts with another `Expr`, which is called left recursion. Some parsers don't allow that,
but Recursa's does.

## Allow parentheses

`#[group(prefix(LPAREN), suffix(RPAREN))]` accepts parentheses around any `Expr`. They aren't in the tree:
the `Multiply` below holds an `Add`, and nothing else records that there were parentheses. The pretty-printer adds parentheses where the
tree needs them, and it can also [keep the others](../reference/precedence.md#parentheses) from the source.

```text
{{#include ../../../../examples/lighting/trees.txt:grouped}}
```

## Declare precedence

The enum doesn't say whether `40 + 2 * 10` is 60 or 420. The
[`precedence`](../reference/precedence.md) section of `tokens!` does:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:precedence}}
}
```

- A higher `bp` binds more tightly. `*` has 20 and `+` has 10, so `40 + 2 * 10` is 60.
- `left` groups from the left, so `10 - 3 - 2` is `(10 - 3) - 2`.
- `right` groups from the right.
- `nonassoc` doesn't allow grouping, so with it on `<`, `a < b < c` is an error.

List the levels from lowest to highest. Only their order matters, so you can leave gaps.

Without the parentheses, the same numbers give a different tree:

```text
{{#include ../../../../examples/lighting/trees.txt:product_first}}
```

## Use one token for two operators

The `-` token is used for subtraction and for negative numbers, and these need different levels.
In the table, `NEGATIVE` is the name of a level that has no token. `#[parse(prec = NEGATIVE)]`
applies that level to the `Negative` variant, so `-2 * 3 + 1` means `((-2) * 3) + 1`.

## Evaluate an expression

The levels have already decided the shape of the tree, so evaluation is a `match`:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:evaluate}}
```
