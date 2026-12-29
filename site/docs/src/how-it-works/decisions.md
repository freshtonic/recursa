# Design decisions

Most of these decisions came out of work on [pgtk](https://github.com/freshtonic/pgtk), whose
SQL grammar follows PostgreSQL's own. That grammar has about 1,700 nodes, and it showed us which
ideas didn't work at that size.

## One kind of parser

Recursa first generated recursive-descent parsers. When we compared pgtk with PostgreSQL's own
parser, which bison generates, pgtk took 3.4 times as long, and each level of nesting cost about
7.5 times as much. Recursive descent makes a function call for each level. A bison parser pushes
a small number onto a stack.

So we added an LALR(1) parser, and for a while you could choose between the two. The new one was
the one worth keeping. We removed recursive descent instead of maintaining both, which means
that every grammar now has to settle its LALR(1) [conflicts](../reference/conflicts.md).

## Precedence works as it does in bison

We used to give each operator binding powers, in the style of a Pratt parser. To restrict which
operators could appear in some part of the grammar, Recursa copied the rules for expressions
without the ones that weren't allowed. In pgtk those copies came to 2,301 rules, where
PostgreSQL's grammar has 104.

PostgreSQL uses bison's declared levels, so we switched to the same system with the same rules.
Recursa no longer makes the copies. You write a
[restricted expression](../reference/precedence.md#restricted-expressions) yourself where you
need one, as PostgreSQL's authors do.

## Node declarations don't name their containers

You used to write the real Rust types, with `Vec` and `Box` in them. That tied the grammar to one
way of storing the tree. We replaced them with declarations such as `one_or_many!(T)`, which say
how many values there are and leave the storage to a setting. It was a breaking change with no
transition period, because pgtk was the only project using Recursa at the time.

## Tokens go on the side that they're on

Until version 0.3.0, one attribute held all the tokens around a value, with `this` in place of the value:
`#[tok(LET, this, SEMICOLON)]`. You had to find `this` to know which tokens came first, and leaving it
out changed what the attribute meant on an optional field. We replaced it with `#[prefix(LET)]` and
`#[suffix(SEMICOLON)]`. A token that must be there without the optional value now says so, with
[`always(…)`](../reference/attributes.md#always).

## No partial results

An earlier version could show a partial tree for invalid input in the Explorer. In a large
grammar, that added about 11 MB of generated code to every build. Only
[document framing](../reference/framing.md) relied on it, and framing could be done without it.
We removed it, and now a parse either succeeds or reports an error. That rules Recursa out for
editors that need a tree for incomplete code.

## Checks can run your code

Recursa has [rejection rules](../reference/rejections.md) for input that has valid syntax but
isn't allowed, and it can analyse them during the build. pgtk also needed checks that compare
values. In `row OVERLAPS row`, for example, PostgreSQL counts the values in each row. We didn't
want to add a new kind of rule to Recursa for each of PostgreSQL's checks, so you can write a
[validation function](../reference/validation.md) instead. Recursa can't analyse those
functions, and random trees may contain values that they refuse.

## Entry points are optional

By default, you can parse any node on its own. pgtk only ever parses statements and expressions,
but it was paying for parse methods on all 1,700 nodes. Listing those two in
[`entry_points`](../reference/grammar-settings.md#entry_points) cut the compile time of its
grammar crate from about 89 seconds to 59.

## The flat tree was removed

For a time, Recursa could also generate a compact "flat" tree, which we expected to be faster to
parse. In pgtk's benchmarks it was about 5% slower than the arena version. It also roughly
doubled the generated code, and removing it cut the compile time of pgtk's grammar crate from
about 169 seconds to 119. Use [`arena_ast`](../reference/grammar-settings.md#arena_ast) if you
want a compact tree.

## The Explorer runs on your computer

The [Explorer](../reference/explorer.md) shows your own types, and a ready-made program couldn't
know about them. You build a small program that contains your grammar, and it accepts connections
from your computer only. We decided against a shared online version because it would need a stable
protocol and much more work on security.
