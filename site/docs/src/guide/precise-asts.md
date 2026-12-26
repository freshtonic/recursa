# Design a precise AST

Recursa gives you the primitives to define precise ASTs. In a precise AST, it isn't
possible to represent a tree that can't be printed and parsed back. To achieve this, follow
these rules.

## Use enums and structs for different things

Use enums for the parts of your AST that are mutually exclusive, and structs for the parts that
can vary independently.

In the lighting grammar, `Statement` is an enum because each statement is a `Let`, a `Light` or an
`Announce`. `Light` is a struct because its name, brightness and modes can each change without
affecting the others.

## Say whether a list can be empty

If a list can be empty, use `zero_or_many!`, which is backed by a `Vec`. If the syntax needs at
least one item, use [`one_or_many!`](lists.md), which is backed by a `Vec1`. Code that builds a tree
then can't create an empty list where the parser wouldn't accept one.

## Leave parentheses out of the tree

The shape of a tree already says how its operators group. If your grammar has operators, declare
its parentheses with [`#[group(…)]`](../reference/precedence.md#parentheses), so that they aren't
part of the tree as well.

## Test the round trip

Derive `Arbitrary` and fuzz test a round trip from a tree to text and back. There is a complete test
in [Test with random input](../how-to/random-input.md).
