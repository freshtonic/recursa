# Carry metadata for tools

Status: accepted

A consumer wants to draw the railroad diagrams of its grammar for readers who do not use its Rust
types. Such a tool needs a name and a description for each Node, and the Node is the best place to
write them.

A Node can now declare `#[meta(key = "value", ...)]`. Recursa checks the form, removes the attribute
from the generated type and copies the entries into `NodeDiagramPlan::metadata`. It gives no key a
meaning, so a consumer can add a key without a change to Recursa.

`recursa_codegen::diagram_plan` returns the plan of a grammar without generating the parser. It takes
the Cargo features as an argument, so a tool can compare the configurations of one grammar in one
process. An expanded box of a plan now also names the Node it expands, as a linked box does.

We rejected fixed keys such as `name`, because Recursa would then own the vocabulary of every tool.
We rejected reading the doc comments, because they describe the Rust type to its users.

`#[meta(...)]` is on a Node only. A variant or a field has no entry in the diagram plan, so an
attribute there is an error and not silence.
