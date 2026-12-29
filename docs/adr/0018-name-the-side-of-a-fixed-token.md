# Name the side of a fixed token

Status: accepted

Design: [`docs/ast-node-declarations.md`](../ast-node-declarations.md), "Fixed tokens".

`#[tok(A, this, B)]` put every fixed token of a declaration in one list, with `this` in place of the
value. The reader had to find `this` to see which tokens came first. A list without `this` meant
something else again: on an `Option` field, `#[tok(A, this)]` required `A` only with the value, and
`#[tok(A)]` always required it.

`#[prefix(A)]` and `#[suffix(B)]` replace it, and `#[token(A)]` is the syntax of a declaration without
fields. Tokens are separated by spaces, as they are in the source that they match. An affix belongs to
its value. A token that is required without the value says so, with `always(...)`.

On a list, a plain affix is once around the list, and `#[prefix_each]` and `#[suffix_each]` are around
each element. `#[tok(A, this)]` on a list was an error, because it could mean either.

`#[tok]` is `RCA3113`, whose message gives the replacements. `RCA3104`, for a list with two `this`, is
retired and never reused. `tools/ast-node-converter --tok` rewrites all three attributes in a grammar, with the same meaning.

`#[group(OPEN, this, CLOSE)]` becomes `#[group(prefix(OPEN), suffix(CLOSE))]`, so `this` is gone from
every attribute. A comma separates its arguments, which include `redundant = keep`, and each side has one
token.

`#[presence(A, B)]` becomes `#[presence(A B)]`. It matches its tokens in order, all of them or none, as
`optional(A B)` does.
