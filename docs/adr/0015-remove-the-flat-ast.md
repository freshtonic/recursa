# Remove the Flat AST

Status: accepted

This supersedes [ADR 0007](0007-derive-flat-asts-from-the-primary-ast.md),
[ADR 0008](0008-keep-flat-asts-semantic-only.md),
[ADR 0009](0009-give-each-flat-ast-its-own-typed-stores.md) and
[ADR 0012](0012-tiered-flat-storage.md).

The Flat AST was a parse-performance experiment: a second, lifetime-free representation of every
Node, built by a second set of reduce actions into typed pools, a shared pool, a list store and a
text pool. It did not pay off. The full-corpus benchmarks in freshtonic/pgtk#161 measured it about
5% slower than the arena AST, and it was marked experimental and unstable in #174. Its cost was
large and paid by every grammar that enabled it: it roughly doubled the generated reduce code,
pretty-printing code, traversal code and requirement walks, and every reduce-time check needed a
second form (`#[validate(path, flat = path)]`). In pg-sql, removing it cut the compile of the
grammar crate's library from about 169 s to about 119 s. pg-sql, the only consumer, moved its
analyzer onto the arena AST, which now offers node identity and generic child access.

The Flat AST is therefore removed: the `flat` grammar flag, the `#[flat(...)]` declaration
attribute, the `flat = path` argument of `#[validate(...)]`, the generated `Flat{Ident}` types and
`FlatAst` owner, the flat reduce actions, the `flat`, `flat_owner`, `flat_pretty` and `flat_visit`
modules of `recursa-core`, and the facade's `Flat*`, `Handle`, `List`, `Text` and `SideTable`
exports. The arena AST (`arena_ast`) is Recursa's compact representation.

Each removed authoring surface keeps a migration diagnostic, as the Pratt removal did
([ADR 0011](0011-declared-precedence-replaces-pratt.md)): the grammar flag and the `flat = path`
argument are refused with a message that names the removal, and `#[flat(...)]` reports `RCA3141`.
The derive macro keeps `flat` in its helper-attribute list so that diagnostic wins over Rust's
unknown-attribute error. `RCA3142` and `RCA3143` are retired and never reused.

The LR extent stack stays: a grammar that declares a rejection rule still demands it to position a
rejection at one list item. The Miri lane, which covered the flat storage module's pointer casts,
now covers the type-erased LR value stack.

The flat design document and its allocation research are removed with the code. They remain in the
repository history.
