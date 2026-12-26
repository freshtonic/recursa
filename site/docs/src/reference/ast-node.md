# The ast_node! macro

`ast_node!` contains one or more structs or enums. Structs can have named fields, unnamed
fields or no fields. The types get the names that you declare, in the same module.

## Field types

| You write | Generated type |
|---|---|
| `T` | `T` |
| `Option<T>` | `Option<T>` |
| `boxed!(T)` | `Box<T>` |
| `zero_or_many!(T)` | `Vec<T>` |
| `one_or_many!(T)` | `Vec1<T>` |
| `Option<one_or_many!(T)>` | `Option<Vec1<T>>` |

You can add `boxed!` at any level, as in `one_or_many!(boxed!(T))`. These aren't allowed:

- a list directly inside a list
- `Option<zero_or_many!(T)>`, because an empty list already means "none"
- `Box`, `Vec` and `Vec1` written directly

A `bool` field is allowed only with `#[presence(…)]`.

[`arena_ast`](grammar-settings.md#arena_ast) changes the generated containers.

## Visibility

Types and struct fields are `pub` unless you write another visibility, such as
`pub(crate)`.

## Lifetimes

Don't write lifetimes in `ast_node!`. Recursa adds one lifetime, `'input`, to each type that
needs it. In code outside the macro, write it as usual:

```rust,ignore
impl<'input> Name<'input> {
    // …
}
```

## Generic types

A node can have type parameters, with ordinary bounds and `where` clauses. Each generic node
must be used with a concrete type somewhere in the grammar, such as a field of type
`Wrap<Name>`. Default type parameters and const parameters aren't supported.

## Type aliases

You can use an ordinary `type` alias as a field type. Declare it outside the macro with its
lifetime, and leave the lifetime out where you use it:

```rust,ignore
type MaybeName<'a> = Option<Name<'a>>;

recursa::ast_node! {
    pub struct Root {
        pub name: MaybeName,
    }
}
```

## Other attributes

Doc comments, `#[cfg]`, `#[cfg_attr]` and `#[derive]` work as they do on any Rust type. Put
them inside the macro, on the item they apply to. `#[cfg]` and `#[cfg_attr]` can also go on a whole
`ast_node!`. Recursa's own attributes are listed in [Attributes](attributes.md).
