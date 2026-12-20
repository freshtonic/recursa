# Declared parse entry points

Status: accepted

Every generated Node used to be a parse entry point: the LALR construction added one start rule
per grammar type, and generation emitted `parse`, `parse_spanned` and `parse_without_spans` and a
`Parse` implementation for each. A large grammar pays for that in code nobody calls. pg-sql has
about 1,700 Nodes, but its callers parse only statements and expressions; every other Node is
reached from inside one of those.

A grammar may now list its entry points:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    entry_points(Statement, Expr),
}
```

Only the listed Nodes, and the framing island when the grammar declares `framing(...)`, get a start
state, the generated parse methods, a `Parse` implementation and an explorer root. Every other Node
keeps its reduce actions, traversal, pretty-printing and other capabilities, and parses only inside
an entry point. Without `entry_points(...)` every Node remains an entry point, so existing grammars
are unchanged.

Each listed path must resolve to a generated Node: a path that names anything else is an
`InvalidConfiguration` diagnostic (`RCA2002`), and an unresolved name is `RCA2012` as anywhere
else. An empty list, or a second `entry_points(...)`, is a grammar syntax error.

In pg-sql, declaring `Statement` and `Expr` cut the grammar crate's library compile from about
89 s to about 59 s (Cargo, four cores, no incremental), the rlib from 429 MB to 176 MB, the
generated Rust from 47 MB to 37 MB and the LR tables from 2.03 MB to 1.63 MB.

Fewer start rules also put the end marker in fewer FOLLOW sets, so the end-marker reduce/reduce
settlement in [the LALR parser design](../table-driven-parsing.md) applies to fewer states.

Tests that checked one inner Node through its own `parse` now parse the statement or expression
that holds it and find the Node there.
