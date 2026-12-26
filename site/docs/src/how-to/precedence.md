# Set operator precedence

List the operators in the `precedence` section of `tokens!`. Put the operators that bind
least tightly first:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:precedence}}
}
```

Here `*` binds more tightly than `+` and `-`. `NEGATIVE` is a level for the minus sign in
front of a number, and one variant of the expression enum uses it:

```rust,ignore
#[parse(prec = NEGATIVE)]
Negative(#[tok(MINUS, this)] boxed!(Self)),
```

The whole enum is on the [Operators](../guide/operators.md) page of the guide. If your grammar needs
different operators in different places, use a
[restricted expression](../reference/precedence.md#restricted-expressions).
