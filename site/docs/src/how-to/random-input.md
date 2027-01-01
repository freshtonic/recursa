# Test with random input

Recursa can create random trees. You can print each one, parse the result and check that you get
the same tree:

1. Turn on the `arbitrary` feature of `recursa`.
2. Add `Arbitrary` to `derives(…)`.
3. To compare the trees, also add `Clone`, `Debug` and `PartialEq`.
4. Add the `arbitrary` crate to your dev dependencies.

```rust,ignore
{{#include ../../../../examples/lighting/tests/recipes.rs:samples}}
```

If your grammar has operators, declare its parentheses with
[`#[group(…)]`](../reference/precedence.md#parentheses). With a variant for them, a printed tree
can parse to a tree with more of those variants.

The test turns random bytes into a tree. You can also get the bytes from a fuzzer or a
property testing crate.

## Leave out some variants

- `#[omit(Arbitrary)]` on an enum variant means that it is never used in a random tree.
- `#[implausible]` marks a variant that parses but isn't a realistic example. It is left
  out only if you ask for realistic samples:

```rust,ignore
let script = recursa::SampleMode::Plausible.scope(|| Script::arbitrary(&mut input));
```

## Samples that make sense

`Arbitrary` creates trees that parse, but not always trees that make sense. A random SQL query, for
example, names tables that don't exist. With the [`plausible`](https://docs.rs/plausible) crate,
you give the sampler a context that says what exists:

1. Turn on the `plausible` feature of `recursa` instead of `arbitrary`. You can't use both.
2. Add `Plausible` to `derives(…)`.
3. Name the type of your context in `grammar!`.
4. Say where the grammar uses the context.

This grammar samples commands for the lights of one home:

```rust,ignore
recursa::grammar! {
    module = crate::home,
    derives(Debug, Pretty, Plausible),
    plausible(context = Home<'_>),
}

pub struct Home<'home> {
    pub lights: &'home [&'home str],
}

recursa::ast_node! {
    pub enum Statement {
        #[plausible(when = |home| !home.lights.is_empty())]
        Light(Light),
        Announce(Announce),
    }
}

recursa::ast_node! {
    #[prefix(LIGHT)]
    pub struct Light {
        #[plausible(with = light_name)]
        pub name: Name,
    }
}

fn light_name<'input>(input: &mut Unstructured, home: &mut Home) -> Result<Name<'input>> {
    let light = input.choose(home.lights)?;
    Ok(Name { text: NameText::new(*light) })
}
```

`Unstructured` and `Result` come from `recursa::plausible`. To create a sample, give it random bytes
and the context:

```rust,ignore
use recursa::plausible::{Unstructured, UnstructuredExt};

let mut home = Home { lights: &["hall", "kitchen"] };
let statement: Statement = Unstructured::new(&bytes).arbitrary_in(&mut home)?;
```

- `#[plausible(when = …)]` on a variant takes a function from `&Home` to `bool`. The variant is
  used only if the function returns `true`. If no variant is left, the sample is an error.
- `#[plausible(with = …)]` on a field takes a function that creates the whole field, including its
  box or list. The function gets the context as `&mut Home`.
- `#[omit(Plausible)]` on a type lets you write its `Plausible` implementation yourself. For a
  token, write `#[node(omit(Plausible))]` on the field that declares it.
- `#[omit(Plausible)]` on a variant means that it is never used. A variant marked `#[implausible]`
  isn't used either, unless the enum has no others.

Fields are created in the order of their declaration. A function can therefore add a name to the
context, and later fields can use it. If Recursa drops a value because a
[rejection rule](../reference/rejections.md) or a [validation function](../reference/validation.md)
refuses it, changes to the context stay.

Write a lifetime in the context type as `'_`. Without the `plausible(…)` setting, the samplers
accept a context of any type, such as `()`, and `when` and `with` can't look inside it.

With [`arena_ast`](../reference/grammar-settings.md#arena_ast), the context also holds the arena.
Your functions get an `InArena<'input, Home>`, which you can use like a `Home`. Its `arena`
field is the arena, for a function that creates a box or a list:

```rust,ignore
let arena = bumpalo::Bump::new();
let mut context = recursa::InArena::new(&arena, home);
let statement: Statement = Unstructured::new(&bytes).arbitrary_in(&mut context)?;
```

The [Explorer](../reference/explorer.md) creates its samples with `Arbitrary` only.
