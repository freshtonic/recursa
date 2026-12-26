# Lists, options and boxes

## Say how many

| You write | It matches | You get |
|---|---|---|
| `T` | Exactly one | `T` |
| `Option<T>` | One or none | `Option<T>` |
| `zero_or_many!(T)` | Any number | `Vec<T>` |
| `one_or_many!(T)` | At least one | `Vec1<T>` |
| `Option<one_or_many!(T)>` | No list, or a list with at least one item | `Option<Vec1<T>>` |
| `boxed!(T)` | Exactly one | `Box<T>` |

`Vec1` is a list that is never empty, so reading its first item can't fail.

`zero_or_many!(T)` and `Option<one_or_many!(T)>` accept the same input. Use `zero_or_many!`
unless a missing list means something different from a list. With the `Option` form, code that
reads the tree must handle the missing list first, and can then rely on a first item.

## Tokens on a list field

`#[tok(…)]` on a list field could mean two things. For example:

```rust,ignore
pub struct Light {
    #[tok(WITH, this)]
    #[sep(COMMA)]
    pub modes: one_or_many!(Mode),
}
```

This could match `with steady, dimmed` or `with steady, with dimmed`. Recursa reports
`RCA3152` and asks you to choose:

- For one `with` before the whole list, put the list in its own struct and put
  `#[tok(WITH, this)]` on that struct. The lighting grammar does this with `Modes`.
- For a `with` before every item, write `this_each` instead of `this`.

## Types that contain themselves

A Rust type can't contain itself directly. Use `boxed!(…)` where you would normally use
`Box`:

```rust,ignore
Negative(#[tok(MINUS, this)] boxed!(Self)),
```

Recursa doesn't add boxes automatically.

Next: [Operators](operators.md)
