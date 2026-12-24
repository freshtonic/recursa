# How it works

Recursa does its thinking while your crate builds. By the time your program runs, the
hard decisions have been turned into tables, and parsing is mostly a matter of looking
things up.

![Your grammar module goes through the generator at build time to make a lexer, parser tables and types. At run time, source text becomes tokens and then your tree.](assets/pipeline.svg)

## The lexer

All your fixed words, patterns and matchers are considered together. Where two of them
could match at the same place, the lexer decides by how far each match reaches, whether
it is an exact fixed token, and any priority you gave it. **The order you wrote them in
never decides.** Moving a line in `tokens!` can't change what your language means.

Regular expressions can't count, so they can't match nested comments. For those jobs
Recursa has a fixed set of matchers: nested regions, regions that open and close with
the same mark, runs of operator characters and a few more.

**The cost:** you can't run your own code inside the lexer. If no pattern or matcher
fits your token, Recursa can't lex it. In return, the generator can examine every
rule before your program exists.

## The parser

The parser is LALR(1), the family that yacc and bison made famous. Recursa works out
every state the parser can be in, and packs what to do in each into tables. At run time
it reads a token, checks the table, and either moves along or finishes a node.

When it finishes a node it builds one of your types on the spot. There is no generic
parse tree in the middle to convert.

Left recursion is welcome. `Add(boxed!(Self), …)` is a normal thing to write, and gives
you left-to-right addition without a trick.

**The cost:** the "1" in LALR(1) is one token of lookahead. Some grammars that a person
finds obvious need reshaping before a parser like this agrees. A
[lookahead filter](https://github.com/freshtonic/recursa/blob/main/docs/table-driven-parsing.md#lookahead-filters)
covers the common case where one word changes meaning because of the next.

## Conflicts

Sometimes two rules both want the same token. Many tools pick one and print a warning
that scrolls past. Recursa stops the build.

You have two ways to settle it. For operators, declare a `precedence` table, which
follows [bison's rules](https://github.com/freshtonic/recursa/blob/main/docs/declared-precedence.md).
For anything else, name the exact conflict and the winner in the grammar. If a later
edit removes the conflict, the leftover resolution becomes an error too, so old
excuses don't pile up.

There is one exception. When two rules that each wrap a single thing compete only at
the end of the input, the first one declared wins. The
[parser design](https://github.com/freshtonic/recursa/blob/main/docs/table-driven-parsing.md#end-marker-reducereduce)
explains why that is safe.

## Errors

Recursa parses strictly. Broken input gives you an error that says where it happened
and what was expected. It doesn't give you half a tree.

**The cost:** if you're building an editor that needs a tree for code that is still
being typed, Recursa isn't the right tool today.

## What the tree is made of

Token text is borrowed from the source, so the source has to outlive the tree. By
default, lists and boxes use ordinary `Vec` and `Box`. Put `arena_ast` on the grammar
and they are allocated in an arena instead. Your declarations stay as they are, which
is why you write `boxed!(T)` and `zero_or_many!(T)` and leave the container to Recursa.

## Fine print

- Rust 1.88 or newer, with the 2024 edition.
- One parser per grammar, with no alternative parsing styles to choose from.
- Recursa is under active development, and minor versions have removed features. The
  [changelog](https://github.com/freshtonic/recursa/blob/main/recursa/CHANGELOG.md)
  says which.
