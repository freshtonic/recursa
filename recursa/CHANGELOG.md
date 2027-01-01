# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.4](https://github.com/freshtonic/recursa/compare/recursa-v0.3.3...recursa-v0.3.4) - 2027-01-01

### Other

- Merge pull request #211 from freshtonic/agent/project-thread-if8xhk
- move the website's links to recursa-rs.dev

## [0.3.2](https://github.com/freshtonic/recursa/compare/recursa-v0.3.1...recursa-v0.3.2) - 2027-01-01

### Other

- link the website from the crates.io pages

## [0.3.1](https://github.com/freshtonic/recursa/compare/recursa-v0.3.0...recursa-v0.3.1) - 2026-12-31

### Added

- derive Plausible for grammar types
- add the plausible feature

## [0.3.0](https://github.com/freshtonic/recursa/compare/recursa-v0.2.5...recursa-v0.3.0) - 2026-12-29

### Added

- *(codegen)* [**breaking**] separate the tokens of a presence with spaces
- *(codegen)* [**breaking**] name the sides of a group with prefix and suffix
- [**breaking**] replace #[tok] with #[prefix], #[suffix] and #[token]

### Other

- leave the version bump to release-plz

### Upgrade from 0.2

| Before | After |
|---|---|
| `#[tok(A, B, this, C)]` | `#[prefix(A B)]` and `#[suffix(C)]` |
| `#[tok(A)]` on a struct or variant without fields | `#[token(A)]` |
| `#[tok(A)]` on a struct or variant with fields, or on a list | `#[prefix(A)]` |
| `#[tok(A)]` on an `Option` field | `#[prefix(always(A))]` |
| `#[tok(A)]` on any other field | `#[prefix(A)]`, or `#[prefix(always(A))]` to keep the token's span method |
| `#[tok(A, this_each, B)]` | `#[prefix_each(A)]` and `#[suffix_each(B)]` |
| `optional(A, B)` | `optional(A B)` |
| `#[presence(A, B)]` | `#[presence(A B)]` |
| `#[group(A, this, B)]` | `#[group(prefix(A), suffix(B))]` |

The [converter](https://github.com/freshtonic/recursa/tree/main/tools/ast-node-converter) rewrites a
grammar with `--tok`.

## [0.2.5](https://github.com/freshtonic/recursa/compare/recursa-v0.2.4...recursa-v0.2.5) - 2026-12-26

### Other

- Rewrite the website and READMEs in plainer prose
- *(site)* fix contradictions, fill gaps and check links

## [0.2.4](https://github.com/freshtonic/recursa/compare/recursa-v0.2.3...recursa-v0.2.4) - 2026-12-25

### Other

- use the key features list in the README, Rustdoc and website docs
- *(site)* use plain language and split the website into pages
- *(site)* add the guide, the "How do I…?" recipes and a fuller reference
- add the website
- use the loop as the logo
- show the railroad diagrams and say what makes Recursa unique

## [0.2.3](https://github.com/freshtonic/recursa/compare/recursa-v0.2.2...recursa-v0.2.3) - 2026-12-20

### Added

- *(recursa-codegen)* declare a grammar's parse entry points ([#185](https://github.com/freshtonic/recursa/pull/185))

## [0.2.0](https://github.com/freshtonic/recursa/compare/recursa-v0.1.11...recursa-v0.2.0) - 2026-12-19

### Added

- [**breaking**] share element tables, add arena views, remove the Flat AST ([#178](https://github.com/freshtonic/recursa/pull/178))

## [0.1.11](https://github.com/freshtonic/recursa/compare/recursa-v0.1.10...recursa-v0.1.11) - 2026-12-03

### Other

- mark the Flat AST experimental and unstable ([#175](https://github.com/freshtonic/recursa/pull/175))

## [0.1.10](https://github.com/freshtonic/recursa/compare/recursa-v0.1.9...recursa-v0.1.10) - 2026-12-03

### Added

- a plausible sample mode that avoids #[implausible] variants ([#171](https://github.com/freshtonic/recursa/pull/171))

## [0.1.9](https://github.com/freshtonic/recursa/compare/recursa-v0.1.8...recursa-v0.1.9) - 2026-12-02

### Added

- *(pretty)* keep retained comments through provenance-aware Pretty ([#162](https://github.com/freshtonic/recursa/pull/162))

### Other

- *(framing)* settle candidate boundaries without re-parsing per candidate ([#166](https://github.com/freshtonic/recursa/pull/166))

## [0.1.4](https://github.com/freshtonic/recursa/compare/recursa-v0.1.3...recursa-v0.1.4) - 2026-10-27

### Added

- *(framing)* frame one byte window of a document

## [0.1.3](https://github.com/freshtonic/recursa/compare/recursa-v0.1.2...recursa-v0.1.3) - 2026-10-26

### Added

- refuse one variant, and validate a Node when its reduce builds it

## [0.1.2](https://github.com/freshtonic/recursa/compare/recursa-v0.1.1...recursa-v0.1.2) - 2026-10-22

### Other

- compare the release stamp with the crate version

## [0.1.1](https://github.com/freshtonic/recursa/compare/recursa-v0.1.0...recursa-v0.1.1) - 2026-10-22

### Other

- release v0.1.1

## [0.1.0](https://github.com/freshtonic/recursa/releases/tag/recursa-v0.1.0) - 2026-10-16

### Added

- declared text rules on a struct field
- refuse a set or one item by its folded identifier text
- reject a set of items that a gram.y action rejects
- answer the requirement queries from the flat form
- give an arena-parsed value the same requirement spans as a value parse
- make a build-configuration gate a declaration that records its requirement
- *(codegen)* cfg on lookahead entries and an optional exclusion
- *(codegen)* cfg on tokens! matchers, literals and lexer_tokens entries
- *(codegen)* cfg on names in the tokens! precedence block
- *(codegen)* cfg on tokens! keyword entries
- traverse and render the Flat AST
- parse directly into the Flat AST
- add flat storage primitives and generated flat types
- declare AST nodes independently of storage
- make a #[greedy(...)] acceptance extend a Pratt expression (protocol 23)
- render railroad diagrams only under cargo doc
- partition exact source into strict islands and recovery regions
- extend construction-free recovery through Pratt expressions
- generate construction-free recovery for compound and container roots
- retain classified trivia in immutable source gaps
- *(codegen)* bound compound generation ([#101](https://github.com/freshtonic/recursa/pull/101))
- add fixed-token presence syntax
- remove authored lexer hooks
- add closed lexical matchers
- *(codegen)* generate named admission sets
- add grammar-erased explorer parsing ([#88](https://github.com/freshtonic/recursa/pull/88))
- generate opaque explorer adapters
- add structured pretty sink
- generate configured AST trait behavior
- generate compound nodes and views ([#64](https://github.com/freshtonic/recursa/pull/64))
- retire legacy parsing facade ([#63](https://github.com/freshtonic/recursa/pull/63))
- generate and load one Node ([#59](https://github.com/freshtonic/recursa/pull/59))
- add Parsed generated parsing facade ([#65](https://github.com/freshtonic/recursa/pull/65))
- produce span-aware nonempty output ([#22](https://github.com/freshtonic/recursa/pull/22))
- compose follow and report parse failures ([#21](https://github.com/freshtonic/recursa/pull/21))
- parse one token through facade ([#20](https://github.com/freshtonic/recursa/pull/20))

### Fixed

- admit a merged kind only where the grammar names it
- make a lookahead token absolute, as bison makes it
- resolve #[greedy(...)] names after lowering and point at the authored site
- *(codegen)* stabilize PostgreSQL grammar integration
- advance generation protocol for lexical output
- preserve closed matcher migration compatibility
- preserve parsed repetition separator provenance

### Other

- Merge branch 'fix/134-absolute-lookahead'
- satisfy the newer cargo manifest and rustdoc lints
- recycle flat store capacity and skip the text pool drop walk
- pre-size the flat store from the remaining token count
- apply the flat AST code review
- Support Arbitrary sampling for arena_ast grammars, with depth-limited termination
- Add optional span capture and LR metrics
- Add arena-backed generated AST support
- Replace dual parser generation with sole LR pipeline
- lower provenance folds and tail decisions for the table-driven style ([#118](https://github.com/freshtonic/recursa/pull/118))
- emit per-terminal expected atoms and check error parity on the twin fixture ([#117](https://github.com/freshtonic/recursa/pull/117))
- render the table-driven parser style end to end ([#113](https://github.com/freshtonic/recursa/pull/113))
- decode frozen dispatch tables once and index their edges by kind
- replace the runtime lexer with one generated logos state machine
- bump the generation protocol to 19 for interned FOLLOW composition
- bump the generation protocol to 17 for #[greedy(...)]
- hash parse-plan identities structurally instead of through Debug text
- bump the generation protocol to 15 for the size-reduction batch
- cover strict-only framing and Explorer, and record ADR 0003
- remove construction-free recovery from the runtime and generator
- complete package metadata and licensing ([#81](https://github.com/freshtonic/recursa/pull/81))
- rewrite workspace READMEs ([#78](https://github.com/freshtonic/recursa/pull/78))
- Generate repetitions and transactional provenance
- bootstrap recursa workspace (port-plan M0a)
