# Refuse syntax without a variant

Status: accepted

Design: [`docs/declared-rejections.md`](../declared-rejections.md), "Refused forms".

Some actions of a `gram.y` refuse a form that their rule matched, such as `row OVERLAPS row` with a
row of three values. To give the same message at the same place, the grammar must match the form.
Before, that needed a variant: `#[reject(variant(V))]` refused it, or a validation hook did. The
type then held values that no parse returns, every `match` handled them, and a sampler could build
them.

An enum can now declare `#[refused(syntax(...), message = "...", cite = "...")]`. `syntax(...)` holds
the fields of the form, written as the fields of a tuple variant. The form is a rule of the grammar,
with the tokens, operands and precedence of a variant, and its reduce ends the parse with an
ordinary declared rejection. The generated enum has no variant for it, so the type says what the
language accepts.

Analysis gives the form a variant with a reserved name and the rule `#[reject(variant(...))]`. That is
how a grouping already works ([ADR 0017](0017-groupings-without-a-variant.md)), so the LR
construction did not change.

The declaration is on an enum only. A struct is one form, so a struct that could also be a refused
form is an enum of one variant.

`#[reject(variant(V))]` stays. It suits an enum that describes more than one place, where a variant is
valid in one place and refused in another.

A function that computes the message needs no new declaration. A refused form can hold one Node, and
`#[validate(path)]` on that Node can choose a more specific note. We rejected a function on the
declaration itself, because it would take the fields of the form, and the types that a reduce pops
would then depend on the signature of the function.

We rejected a form that a restricted expression can admit. A restriction lists variants by name, and
a form has none, so the restricted expression reports ordinary unexpected input there.

Railroad diagrams and the explorer leave a refused form out, because they describe the language that
the parser accepts. The documentation of the enum lists the message of each form.
