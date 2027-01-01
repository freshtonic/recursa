# Sample in a context, and build arena values directly

Status: accepted

Design: [`docs/declared-rejections.md`](../declared-rejections.md), "Sampling in a context".

`Arbitrary` samples trees that parse, but a tree that parses can still name a table that does not
exist. The `plausible` crate gives a sampler one more argument, a context that says what exists. A
grammar can now derive its trait, `Plausible`.

The context is one type for the whole grammar, and `grammar!` names it, because the sampler of a
Node passes the same context to each child. A variant declares when the context allows it and a
field can name the function that samples it. We rejected a context for each Node, because a parent
would then need a conversion for every child.

The arena form of `Arbitrary` samples a seed mirror, because `Arbitrary::arbitrary` has no argument
that could carry an arena. `Plausible` has one, so its arena form takes `InArena`, the arena
together with the author's context, and builds the arena value directly. Authored functions then
see the real Node types, which a seed mirror would hide.

A sampler that retries a refused value does not undo what the value wrote to the context. We
rejected a copy of the context before each attempt, because every context would then need `Clone`,
also in the grammars that have no rejection rule.

The sampler also runs the validation hooks (ADR 0013) and retries a value that one refuses.
`Arbitrary` can't, because its arena form samples a seed mirror and a hook takes the Node.

The two cargo features are mutually exclusive, so a grammar that derives both traits is an error.
