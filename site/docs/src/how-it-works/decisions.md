# Design decisions

This page explains the main choices behind Recursa and what each one costs.

## One kind of parser

Earlier versions could generate two kinds of parser, and you chose between them. Now there is
only the LALR(1) parser.

LALR(1) parsers use little time and memory for nested input, because each level of nesting
adds a few bytes to a stack instead of a function call. Keeping a second parser would have
meant maintaining two sets of behaviour for no clear benefit.

The cost is that you must settle the LALR(1) conflicts in your grammar. See
[Conflicts and lookahead](../reference/conflicts.md).

## Precedence works as it does in bison

Recursa used to give each operator its own binding powers, in the style of a Pratt parser. It
now has one table of levels with the same rules as bison.

This makes it possible to follow an existing bison grammar closely. PostgreSQL's grammar was
the test case. It also makes the parser smaller, because the old approach had to copy many
rules.

The cost is that you write [restricted expressions](../reference/precedence.md#restricted-expressions)
by hand.

## Node declarations don't name their containers

You write `one_or_many!(T)` and not `Vec<T>`. The declaration says how many values there are,
and the grammar's settings say how they are stored.

The cost is a few macros to learn in place of familiar types.

## No partial results

The parser, the Explorer and document framing all either succeed or report an error. An
earlier version could show a partial tree for invalid input. It added about 11 MB of generated
code to a large grammar, and only document framing relied on it, so it was removed.

The cost is that Recursa isn't suited to editors that need a tree for incomplete code.

## Checks can run your code

Most checks that syntax can't express are [rejection rules](../reference/rejections.md), which
Recursa can analyse. Some checks need real code, such as comparing the length of two lists. A
[validation function](../reference/validation.md) can do that, and it reports errors in the
same way as a rule.

The cost is that Recursa can't analyse those functions. For example, random samples may
contain values that they refuse.

## A small set of entry points, if you want it

Every node can be parsed on its own by default. That is convenient for a small grammar but
expensive for a large one. [`entry_points`](../reference/grammar-settings.md#entry_points) lets
you list the few types that you parse directly.

## An alternative tree format was removed

For a time, Recursa could also generate a compact "flat" tree. In benchmarks it was about 5%
slower than the arena version, and it roughly doubled the amount of generated code. Use
[`arena_ast`](../reference/grammar-settings.md#arena_ast) if you want a compact tree.

## The Explorer runs on your computer

The [Explorer](../reference/explorer.md) is a small program that you build with your own
grammar, and it accepts connections from your computer only. A shared online version would need
much more work on security, so there isn't one.
