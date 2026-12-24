# Shapes

Every type in `ast_node!` is a rule of the grammar. Rust gives you two kinds of type, and
they happen to be the two things a grammar needs.

- A **struct** is a sequence: this, then this, then this.
- An **enum** is a choice: this, or this, or this.

## Around and between

A struct's fields are parsed in order. Everything that isn't worth keeping goes in
attributes:

```rust,ignore
{{#include ../../../examples/signalbox/src/grammar.rs:signal}}
```

- `#[tok(SIGNAL, this, SEMICOLON)]` on the struct wraps the whole thing.
- `#[tok(AT, this)]` on a field puts a word in front of that field.
- `#[sep(COMMA)]` goes between the items of a list.

![Railroad diagram of a signal: the word signal, a name, the word at, an expression, an optional show part, and a semicolon](assets/railroad-signal.svg)

Text that is only there for the parser, such as `signal` and `;`, is checked and dropped.
It isn't in your tree, so your code never has to step over it.

## Maybe, some, several

| You write | It means | You get |
|---|---|---|
| `T` | Exactly one | `T` |
| `Option<T>` | One or none | `Option<T>` |
| `zero_or_many!(T)` | Any number | `Vec<T>` |
| `one_or_many!(T)` | At least one | `Vec1<T>` |
| `Option<one_or_many!(T)>` | A list that may be missing, but not empty | `Option<Vec1<T>>` |
| `boxed!(T)` | One, on the heap | `Box<T>` |

`Vec1` is a list with a promise: it has a first element. If your language says that a list
can't be empty, `lamps[0]` can't panic.

Look at `show` again. The word `show` is on the `Show` struct, not on the `show` field of
`Signal`. That is deliberate. Either all of `show steady, bell` is there, or none of it is.

## One trap, clearly signposted

What should this parse?

```rust,ignore
pub struct Signal {
    #[tok(SHOW, this)]
    #[sep(COMMA)]
    pub lamps: one_or_many!(Lamp),
}
```

It could be `show steady, bell`, or it could be `show steady, show bell`. Recursa won't
guess. It stops with `RCA3152` and asks you to choose:

- For one `show` in front of the whole list, put the list in its own struct, and put
  `#[tok(SHOW, this)]` on that. This is what `Show` is for.
- For a `show` in front of every item, write `this_each` instead of `this`.

## Types that contain themselves

Rust needs to know how big a type is, so a type can't directly contain itself. Write
`boxed!(…)` where you would write `Box`:

```rust,ignore
Group(#[tok(LPAREN, this, RPAREN)] boxed!(Self)),
```

Recursa won't add boxes for you. It would rather you knew where they were.

Next: [Operators](guide-operators.md), where `boxed!(Self)` appears on both sides.
