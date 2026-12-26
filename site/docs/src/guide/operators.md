# Operators

An expression is an ordinary enum. Each operator is a variant with an operand on one or
both sides:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:expr}}
```

`Add` starts with another `Expr`. This is called left recursion, and Recursa supports it.

## Allow parentheses

`#[group(LPAREN, this, RPAREN)]` accepts parentheses around any `Expr`. They aren't in the tree:
`(40 + 2) * 10` is a `Multiply` that holds an `Add`. The pretty-printer adds parentheses where the
tree needs them, and it can also keep the others from the source. See [Parentheses](../reference/precedence.md#parentheses).

## Declare precedence

The enum alone is ambiguous: `40 + 2 * 10` could be read in two ways. The `precedence`
section of `tokens!` settles it:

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

## Use one token for two operators

The `-` token is used for subtraction and for negative numbers, and these need different
levels. `NEGATIVE` in the table isn't a token. It is a name for a level, and
`#[parse(prec = NEGATIVE)]` applies that level to the `Negative` variant. As a result,
`-2 * 3 + 1` means `((-2) * 3) + 1`.

## Evaluate an expression

The tree already has the right shape, so evaluation is a `match`:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:evaluate}}
```

See [Precedence](../reference/precedence.md) for the exact rules.

Next: [Design a precise AST](precise-asts.md)
