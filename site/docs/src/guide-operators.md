# Operators

Expressions are where parsers traditionally get unpleasant. `40 + 2 * 10` has one meaning
to a person and two to a grammar, and `10 - 3 - 2` is worse.

Here is how it looks in Recursa:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:expr}}
```

Each operator is a variant with a box on one or both sides. `Add` really does start with
another `Expr`. If you have met parsers that fall down a hole when you do that, this isn't
one of them.

## Who goes first

On its own, that enum is ambiguous, and Recursa would refuse to build it. The `precedence`
section in `tokens!` settles the matter:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../examples/signalbox/src/grammar.rs:precedence}}
}
```

- **A higher `bp` holds on tighter.** `*` has 20 and `+` has 10, so `40 + 2 * 10` is 60.
- **`left` groups from the left.** `10 - 3 - 2` is `(10 - 3) - 2`, which is 5.
- **`right` groups from the right.** That suits assignment and powers.
- **`nonassoc` refuses to group at all.** With it on `<`, writing `a < b < c` is an error.

Levels go in ascending order, and only the order matters. The gaps are for the operator
you will think of on Thursday.

## The same mark, twice the work

`-` subtracts, and it also makes things negative. Those need different levels, but there is
only one token.

So `NEGATIVE` in the table isn't a token at all. It is a name for a level, and
`#[parse(prec = NEGATIVE)]` says that the `Negative` variant uses it. Now `-2 * 3 + 1`
means `((-2) * 3) + 1`.

## Walking away with the answer

Because the shape is settled by the time you see it, working out a value is a `match`:

```rust,ignore
{{#include ../../../examples/signalbox/src/lib.rs:evaluate}}
```

There is no sorting out of precedence here. The tree already did it.

The [full rules](https://github.com/freshtonic/recursa/blob/main/docs/declared-precedence.md)
follow bison's, down to the ties.

Next: [Using the tree](guide-tree.md).
