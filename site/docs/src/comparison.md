# Compare parser tools

LALRPOP, pest, chumsky and winnow are other ways to write a parser in Rust. The main difference from
Recursa is where the syntax tree comes from.

## At a glance

| | You write | You get back |
|---|---|---|
| Recursa | The types of the tree, with tokens as attributes | Those types |
| [LALRPOP](https://lalrpop.github.io/lalrpop/) | Rules in a `.lalrpop` file, with Rust code that builds each value | Whatever your code builds |
| [pest](https://pest.rs/book/) | Rules in a `.pest` file or a string | `Pairs`: the rules that matched and their text |
| [chumsky](https://docs.rs/chumsky) | Rust functions made of smaller parsers | Whatever your functions build |
| [winnow](https://docs.rs/winnow) | Rust functions made of smaller parsers | Whatever your functions build |

pest's `Pairs` are the same type for every grammar, so you write code to convert them into your own
types, or derive it with [pest-ast](https://docs.rs/pest-ast).

## When two rules match

Recursa and LALRPOP analyse the grammar while your crate builds. If it's ambiguous, the build fails.
Both accept rules that start with themselves, and both let you declare the precedence of operators
instead of writing a rule for each level.

In pest, chumsky and winnow, the first alternative that matches wins, so the order matters. In pest,
for example, the second half of `"a" | "ab"` never matches. You don't have to resolve conflicts, but nothing tells you that
one alternative hides another. A rule that starts with itself is a build error in pest and doesn't work
in the other two. All three have a separate parser for operators, called `PrattParser` in pest, `pratt`
in chumsky and `expression` in winnow.

## When the input is invalid

| | Result |
|---|---|
| Recursa | The first error, and no tree |
| LALRPOP | An error, or a tree with gaps if you add [recovery rules](https://lalrpop.github.io/lalrpop/tutorial/008_error_recovery.html) |
| pest | The first error, and no `Pairs` |
| chumsky | Several errors and a partial tree, if you add recovery |
| winnow | An error. Recovery is behind the `unstable-recover` feature |

## What else is included

Recursa knows the types and the syntax of your tree, so it can generate a
[pretty-printer](guide/printing.md), [visitors](guide/visitors.md) and
[random trees](how-to/random-input.md) from the same declarations. The other four don't include these.

Railroad diagrams aren't unique to Recursa. chumsky can also draw them, with its `debug` feature on
nightly Rust.

## Which to choose

Choose Recursa if you want a typed tree of a whole language, and you also want to print it, change it
or test it with random input. Its parser looks
[one token ahead](how-it-works/limitations.md), so you may have to restructure some rules.

LALRPOP is the closest alternative. It's the better choice if you need error recovery, or if your
values shouldn't have the same structure as the syntax, because your code decides what each rule
builds. A calculator can compute its result without a tree, for example.

pest suits small text formats where you only need to pick out some of the text. You can try a grammar
in the editor on [its website](https://pest.rs/#editor) before you write any Rust.

chumsky is made for compilers and other programs that show errors to people. It's a better choice
than Recursa for an editor, which needs a tree while the user is still typing. It can also parse syntax
that depends on context, such as Python's indentation.

winnow is close to writing a parser by hand. It handles binary formats and input that arrives in
pieces, and Recursa does neither.

This page describes LALRPOP 0.23, pest 2.9, chumsky 0.14 and winnow 1.0. If something is wrong or out
of date, please [open an issue](https://github.com/freshtonic/recursa/issues).
