# Design a precise AST

Recursa gives you the primitives to define _precise_ ASTs. In a precise AST, it isn't
possible to represent a tree that can't be printed and parsed back. To achieve this, follow
these rules.

## Use enums and structs for different things

Use _enums_ for the parts of your AST that are mutually exclusive, and _structs_ for the
parts that can vary independently.

In the lighting grammar, `Statement` is an enum because a statement is a `Let`, a `Light` or
an `Announce`, and never two of them. `Light` is a struct because its name, brightness and
modes can each change without affecting the others.

## Say whether a list can be empty

- Use `zero_or_many!`, which is backed by a `Vec`, for a sequence that can be empty.
- Use `one_or_many!`, which is backed by a `Vec1`, for a sequence that _can't be empty_.

See [Lists, options and boxes](lists.md) for every way to say how many items there are.

## Leave parentheses out of the tree

If your grammar has operators, declare its parentheses with
[`#[group(…)]`](../reference/precedence.md#parentheses), so that they aren't part of the tree.
The shape of the tree already says how the operators group.

## Test the round trip

Derive `Arbitrary`, so that you can fuzz test a round trip from a tree to text and back.
[Test with random input](../how-to/random-input.md) has a complete test.

Next: [Parsed values](parsed-values.md)
