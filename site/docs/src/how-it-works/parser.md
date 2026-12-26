# The parser

Recursa generates an LALR(1) parser. This is the same type of parser that yacc and bison
generate, and it has been studied for decades.

## Tables

During the build, Recursa works out every state that the parser can be in. For each state and
each possible next token, it stores what to do in a table. At run time, the parser reads a
token, looks up the action and does one of two things:

- it accepts the token and moves to a new state
- it completes a rule and builds a node

It builds your types directly. There is no intermediate parse tree to convert.

## Left recursion

A rule can start with itself, as in `Add(boxed!(Self), …)`. This is the natural way to write
operators that group from the left, and some other kinds of parser don't allow it.

## One token of lookahead

The parser decides what to do from the next token only. This makes it fast and predictable, but
some grammars that look clear to a person must be restructured.
[Lookahead filters](../reference/conflicts.md#lookahead-filters) handle the most common case,
where one keyword depends on the word after it.

## Conflicts are errors

If the next token isn't enough to decide, the grammar has a
[conflict](../reference/conflicts.md). Some parser generators pick one option and print a
warning. Recursa stops the build, except in
[one harmless case](../reference/conflicts.md#the-one-case-that-is-settled-for-you).

You settle a conflict with [precedence](../reference/precedence.md) or by naming it in the
grammar. If it later goes away, the leftover declaration is reported too.

## Errors in the input

Parsing either succeeds or returns an error. The error has the position and the tokens that
would have been valid there. The parser doesn't try to recover and continue.
