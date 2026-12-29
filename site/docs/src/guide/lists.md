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

`Vec1` always has a first item, so reading it can't fail.

`zero_or_many!(T)` and `Option<one_or_many!(T)>` accept the same input. `zero_or_many!` is usually
easier to work with, because you can loop over an empty `Vec` without checking for it first.

The lighting grammar has an `Option<Modes>`, and `Modes` holds a `one_or_many!(Mode)`. With modes, you
get a list of them:

```text
{{#include ../../../../examples/lighting/trees.txt:light}}
```

Without any, you get `None`, so you never have to handle an empty list there:

```text
{{#include ../../../../examples/lighting/trees.txt:no_modes}}
```

## Tokens on a list field

`#[prefix]` and `#[suffix]` go once around the whole list. To put tokens around every item, use
`#[prefix_each]` and `#[suffix_each]`:

| You write | It matches |
|---|---|
| `#[prefix(WITH)]` | `with steady, dimmed` |
| `#[prefix_each(WITH)]` | `with steady, with dimmed` |

A list can have both kinds.

On an `Option<one_or_many!(T)>`, Recursa can't tell whether a `#[prefix(WITH)]` should be there
without the list, so it reports `RCA3152`. If `with` and the list always come together, put the list in
its own struct with `#[prefix(WITH)]`, and make a field of that type optional. The lighting grammar
does this with `Modes`. If `with` must be there even without the list, write
`#[prefix(always(WITH))]`.

## Types that contain themselves

As in any Rust type, a value that contains its own type needs a box. Write `boxed!(…)` where you
would normally write `Box`:

```rust,ignore
Negative(#[prefix(MINUS)] boxed!(Self)),
```

Recursa doesn't add boxes automatically.
