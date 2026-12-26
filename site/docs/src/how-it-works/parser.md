# The parser

Recursa generates an LALR(1) parser, the same type that yacc and bison generate.

## Tables

During the build, Recursa works out every state that the parser can be in. For each state and
each possible next token, it stores what to do in a table. At run time, the parser reads a
token and looks up the action. It either accepts the token and moves to a new state, or
completes a rule and builds a node. The nodes are your own types, so there is no parse tree to
convert afterwards.

## Left recursion

A rule can start with itself, as in `Add(boxed!(Self), …)`. Operators that group from the left
are usually written this way. A simple recursive-descent parser can't use a rule like this,
because it would call itself forever.

## One token of lookahead

The parser decides what to do from the next token only, so some grammars that look clear to a
person must be restructured. The most common case is a keyword whose meaning depends on the word
after it. A [lookahead filter](../reference/conflicts.md#lookahead-filters) handles that without
restructuring.

## Conflicts

If the next token isn't enough to decide, the grammar has a
[conflict](../reference/conflicts.md). Some parser generators pick one option and print a
warning. Recursa stops the build, except for
[one conflict at the end of the input](../reference/conflicts.md#the-one-case-that-is-settled-for-you)
where both choices accept the same text.

You settle a conflict with [precedence](../reference/precedence.md) or by naming it in the
grammar. If a later change removes the conflict, Recursa reports the declaration that you no
longer need.

## Errors in the input

A failed parse returns the position of the error and the tokens that would have been valid
there. The parser stops at the first error and doesn't try to recover.
