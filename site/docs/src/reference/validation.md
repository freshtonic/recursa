# Validation functions

If a [rejection rule](rejections.md) can't express a check, write it as a Rust function. Name
the function on a node or on one variant:

```rust,ignore
#[validate(crate::validation::overlaps)]
Overlaps(boxed!(Row), #[prefix(OVERLAPS)] boxed!(Row)),
```

The parser calls the function with a reference to the node as soon as the node is complete. If
the node also has rejection rules about its text, those run first.

The function returns `Result<(), Refusal>`. A `Refusal` contains:

- a `RejectionNote` with the message and the source of the rule. Create it with
  `RejectionNote::new`.
- optionally, which field the error should point at. Without this, the error covers the whole
  node.

The parse then fails in the same way as with a rejection rule: `error.rejection()` returns
your note, and the error code is `RCA4105`.

## Things to know

- The function should depend only on the node. The parser calls it once for each node that it
  builds.

## Random samples

[`Plausible` samples](../how-to/random-input.md#samples-that-make-sense) pass every validation
function: Recursa drops a value that a function refuses, and tries again up to 8 times. If every try
is refused, an optional field is left out, and any other sample is an error. `Arbitrary` samples
don't call these functions, so a sample can be one that the parser refuses.
