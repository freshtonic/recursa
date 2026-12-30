# Documentation gates

Recursa treats authored Rust documentation as an architectural contract. Public APIs explain the
user-facing promise; private items explain ownership, invariants, and phase boundaries needed to
change the implementation safely. Documentation-hidden items are still a matching-version ABI for
generated code and must be documented even though normal Rustdoc output omits them.

In the commands on this page, `FEATURES` is the list at the top of `.github/workflows/ci.yml`.

CI applies one stable, three-layer gate to the seven authored library packages. The example packages
are consumers rather than library surfaces, so they remain outside this gate. Do not replace these
commands with a workspace-wide invocation that accidentally includes examples.

## 1. Authored library lint

Clippy checks public and private authored items for every library target. The explicit package list
is deliberate: it covers all Recursa libraries while excluding examples and binary-only targets.

```bash
cargo clippy \
  -p recursa \
  -p recursa-core \
  -p recursa-codegen \
  -p recursa-diagrams \
  -p recursa-macros \
  -p recursa-test \
  -p recursa-explorer \
  --lib --features "$FEATURES" --locked -- \
  -D warnings \
  -D missing-docs \
  -D clippy::missing-docs-in-private-items
```

Write documentation that states the item's role or contract. For plans and protocol values, record
ordering, identity, compatibility, and validation invariants. For long phase functions, explain why
the work remains together and identify its major phases. A comment that only repeats the identifier
does not satisfy the project contract even if it satisfies the compiler lint.

## 2. Documentation-hidden ABI policy

Stable Clippy intentionally exempts `#[doc(hidden)]` API, so `recursa-test` supplies a syntax-aware
policy test:

```bash
cargo test -p recursa-test --test documentation_policy --locked
```

The test parses the actual authored library module graph with `syn`. It checks feature-gated hidden
items without assuming a particular feature selection and requires documentation on public
descendants of a hidden module, type, or trait. It excludes modules that are provably test-only and
does not interpret macro token bodies, because those are test support or generated tokens rather
than authored library items. Public re-exports inherit the target item's documentation.

Keep this policy syntax-aware. Do not replace it with regular-expression source scanning, and do not
use unstable `--document-hidden-items` or a nightly toolchain.

## 3. Private-item Rustdoc

Rustdoc renders private authored items and rejects broken intra-doc links across the same explicit
library package set:

```bash
RUSTDOCFLAGS="--document-private-items -D rustdoc::broken_intra_doc_links" \
  cargo doc \
  -p recursa \
  -p recursa-core \
  -p recursa-codegen \
  -p recursa-diagrams \
  -p recursa-macros \
  -p recursa-test \
  -p recursa-explorer \
  --features "$FEATURES" --no-deps --locked
```

All three layers run on stable Rust and must remain compatible with the workspace MSRV, Rust 1.88.

## Diagrams in the documentation

The READMEs and the `recursa` crate page show railroad diagrams from `recursa/assets`. They are
generated from the compiled examples, so do not edit them. When an example grammar or the diagram
renderer changes, run `scripts/update-docs-diagrams.sh`. CI runs it with `--check`.

## The website

The website is in `site`. Write it in plain, direct language, without jokes or a theme. Give each
topic its own page, and add the page to `site/docs/src/SUMMARY.md`. Do not link to a Markdown file in
this repository: put the content on the website instead.

These habits make text read as if a language model wrote it. Avoid them on the website, in the
READMEs and in the crate documentation:

| Avoid | Example | Write |
|---|---|---|
| A cost or benefit added to the end of every section | "The cost is a few macros to learn." | The trade-off where it arises, or nothing |
| Denying something nobody suggested | "It is a build error, and never a warning." | "It is a build error." |
| A second sentence that only comments on the first | "This makes it fast and predictable." | One sentence, or delete the comment |
| A general opening before the real case | "Sometimes a token has two uses." | "In SQL, `AND` is an operator, but it's also part of `BETWEEN a AND b`." |
| Three items because three sounds complete | "fast, simple and predictable" | The items that matter |
| Sentences of the same length, one after another | "The parser reads a token. It looks up the action. It builds a node." | Sentences joined by how the ideas relate |
| Text about the page | "This page explains…", "Next: Nodes" | The content itself |
| A pointer as its own sentence | "See [Precedence](…)." | A link on the words that it explains |
| An overview page that lists its section | A list of every page with a description | Where to start, and why. The sidebar has the list |
| Reassurance | "You can ignore this", "one harmless exception" | The reason, once |
| Avoiding a comparison | "Which approach is clearest depends on your application." | What you write in each one |
| The slogan, repeated | "The AST is the grammar" in every introduction | The title and Key features only |
| Words that praise | "sophisticated", "powerful", or italics for emphasis | The plain name |
| Bold labels on every list item | "**No error recovery.** Invalid input gives…" | Prose, with the most important point first |
| A list of reasons or explanations | Bullets that depend on each other | A paragraph. Keep lists for steps and for items that a reader scans |

A contrast is useful when a reader is likely to mix up two things, such as `prefix` and `prefix_each`. The
page of design decisions is written as "we", and says what happened and why. Take its facts from the
records in `docs/adr`. Reference tables and the glossary can stay terse and regular.

Keep the names of the features the same on the home page, on the Key features page, in both READMEs
and in `recursa/src/lib.rs`.

The code samples come from the compiled `agenda`, `lighting`, `expressions`, `keyword-names` and `arena`
examples. The trees and error messages come from `examples/lighting/trees.txt`,
`examples/lighting/errors.txt` and `examples/expressions/tree.txt`, which the tests of those examples
check. The bison grammar in `site/docs/expressions.y` isn't tested, so run `bison` on it if you change
it. The comparison page names the versions of the other tools that it describes. Check it against their
documentation when you update it.
The website also includes the changelogs of `recursa` and `recursa-codegen`. The files in `docs` are
design records, and the website doesn't include them. When a change makes a page of the website
wrong, update that page in the same pull request.

`site/build.py` builds the website and then checks every internal link and anchor. A broken one fails
the build. It doesn't check links to other websites.
