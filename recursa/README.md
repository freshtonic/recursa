<img src="https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/logo.svg" width="96" height="96" alt="Recursa logo">

# recursa

**The AST is the grammar.** `recursa` is the user-facing facade for the Recursa AST-first parser generator.
It re-exports the grammar authoring macros and the public runtime contracts used
by generated grammars.

With Recursa, semantic Node declarations are the grammar's center. Fixed tokens
remain attributes when their text has no semantic meaning. `Option<T>` and the
`zero_or_many!(T)`/`one_or_many!(T)` markers state cardinality, while the selected
AST style determines concrete storage.

With the `diagrams` feature, `cargo doc` draws a railroad diagram for each node.
This one comes from the [JSON example](https://github.com/freshtonic/recursa/tree/main/examples/json):

<img src="https://raw.githubusercontent.com/freshtonic/recursa/main/recursa/assets/railroad-json-value.svg" alt="Railroad diagram of a JSON Value: an object, an array, a string, a number, a boolean or null">

The [website](https://freshtonic.github.io/recursa/) has a
[getting started page](https://freshtonic.github.io/recursa/docs/getting-started.html), a guide and a full
reference.

## Setup

```console
cargo add recursa
cargo add --build recursa-codegen
```

The build script calls the generator's public entry point:

```rust
fn main() -> Result<(), recursa_codegen::GenerateError> {
    recursa_codegen::generate("src/grammar.rs")?;
    Ok(())
}
```

A grammar module combines `grammar!`, `tokens!`, and `ast_node!`:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = sensitive,
}

recursa::tokens! {
    categories { UNRESERVED, RESERVED }
    flags { bare_label }
    keywords {
        WINDOW => "WINDOW" in UNRESERVED + bare_label,
        ROWS => "ROWS" in RESERVED,
    }
    admissions {
        ColId = UNRESERVED + RESERVED,
        WindowRefName = ColId - { ROWS },
    }
    punctuation {
        LBRACKET => "[",
        RBRACKET => "]",
        COMMA => ",",
    }
}

recursa::ast_node! {
    #[tok(LBRACKET, this, RBRACKET)]
    struct Array {
        #[sep(COMMA)]
        values: Option<one_or_many!(Value)>,
    }
}
```

Each metadata-bearing keyword has one category and any number of orthogonal
flags. Named admission expressions may use categories, flags, fixed-token
names, the `keywords` universe, and other admissions with `+` and `-`.
Generation rejects cycles, unknown names, contradictory metadata, and
subtractions that remove nothing; duplicate union membership is a warning.
`#[lex(..., admits(WindowRefName))]` applies the compiled canonical membership
to that generated content-token type.

A `keywords` entry can have `#[cfg(...)]` attributes. Generation evaluates them
against the build configuration and ignores an inactive entry everywhere: in
the lexer, in categories and flags, in admission sets and in the generated
token types. If a keyword changes category between configurations, write two
entries with opposite predicates:

```rust,ignore
recursa::tokens! {
    categories { UNRESERVED, RESERVED }
    keywords {
        #[cfg(feature = "v2")]
        JSON => "JSON" in RESERVED,
        #[cfg(not(feature = "v2"))]
        JSON => "JSON" in UNRESERVED,
    }
}
```

Two active entries with the same name are an error (`RCA3123`). The
`punctuation`, `categories`, `flags` and `admissions` entries accept no
attributes.

A name in a level of the `precedence` block can also have `#[cfg(...)]`
attributes. Generation evaluates them against the build configuration and
removes an inactive name from its level. If all names of a level are inactive,
generation removes the level. Use the same predicate as the token's `keywords`
entry:

```rust,ignore
recursa::tokens! {
    keywords {
        RANGE => "RANGE",
        #[cfg(feature = "v2")]
        PATH => "PATH",
    }
    precedence {
        nonassoc(bp = 110) { RANGE, #[cfg(feature = "v2")] PATH },
    }
}
```

An active name that refers to an inactive token is an error (`RCA3133`), and so
is a `#[parse(prec = NAME)]` that refers to an inactive name. A name can occur
only one time in the block, whatever its predicate. Thus a name cannot move to
a different level in a different configuration.

An entry of the `matchers`, `literals` or `lexer_tokens` section can also have
`#[cfg(...)]` and `#[cfg_attr(...)]` attributes. Generation evaluates them
against the build configuration and ignores an inactive entry everywhere: in
the lexer, in the generated token types and in admission sets. The other
attributes of an active entry, for example `#[node(omit(Arbitrary))]`, stay in
effect. If a lexer rule changes between configurations, write two entries with
the same name and opposite predicates:

```rust,ignore
recursa::tokens! {
    matchers {
        #[cfg(feature = "v2")]
        IntegerLit => next_exclusion(pattern = r"[0-9]+", excluded = r"[A-Za-z0-9_]"),
        #[cfg(not(feature = "v2"))]
        IntegerLit => next_exclusion(pattern = r"[0-9]+"),
    }
}
```

The `excluded` argument of `next_exclusion` is optional. Without it, the
matcher accepts each match of its pattern, whatever scalar follows.

Two active entries with the same name in these three sections are an error
(`RCA3110`). A `#[lex(matcher)]` field whose matcher is inactive is also an
error. The `ignore` entries accept no attributes; a `trivia` entry accepts only
`#[comment(line)]` or `#[comment(block)]`.

A `lookahead` entry can also have `#[cfg(...)]` attributes. Generation ignores
an inactive entry, so two entries with the same merged name and opposite
predicates are permitted. Use the same predicate as the tokens that the entry
names: an active entry that names an inactive token is an error (`RCA3132`).
Gate each reference to the merged name with the same predicate as the entry.

```rust,ignore
recursa::tokens! {
    keywords {
        #[cfg(feature = "v2")]
        FORMAT => "FORMAT",
        #[cfg(feature = "v2")]
        JSON => "JSON",
    }
    lookahead {
        #[cfg(feature = "v2")]
        FORMAT_LA = FORMAT before { JSON },
    }
}
```

## Declared build configurations

A `cfg` predicate removes an element and is then forgotten, so a build knows what it accepts
but cannot say which configuration a parsed value needs. A declared gate keeps both halves.
Name the configurations in the root declaration, in ascending order, and give each one after
the first its Cargo feature:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    configurations(v1, v2 = feature("since-v2"), v3 = feature("since-v3")),
    derives(Requires),
}
```

The first name is the baseline, which every build admits. The enabled features must form a
prefix of the list, because a configuration includes every earlier one; otherwise generation
reports `RCA1017`. The highest enabled name is the configuration the build states, and
generation emits a `Configuration` enum with `ALL`, `BUILD`, `name()`, `id()` and
`from_id(...)` into the grammar module.

`#[config(since = NAME)]` removes its element from a build that excludes it, exactly as
`#[cfg(...)]` does, and records that the element needs `NAME`. `#[config(before = NAME)]` only
removes. Both bounds may appear together. The gate is accepted on an `ast_node!` struct, enum,
field or variant, and on a `tokens!` keyword, matcher, literal, lexer token, lookahead entry
or precedence name.

```rust,ignore
recursa::tokens! {
    keywords {
        #[config(since = v3)]
        NEARBY => "nearby" in RESERVED,
    }
    precedence {
        nonassoc(bp = 100) { OTHER, #[config(since = v3)] NEARBY },
    }
}

recursa::ast_node! {
    pub enum Filter {
        Plain(PlainFilter),
        #[config(since = v3)]
        Nearby(NearbyFilter),
    }
}
```

`#[config_attr(BOUNDS, META, ...)]` gates attributes rather than the element, the way
`cfg_attr` does. Use it for a scoped LR resolution, or for an alternative `#[tok(...)]`:

```rust,ignore
#[config_attr(
    since = v2,
    parse(lr_conflict(action = reduce, against = SelectClause::Json, lookahead = { RPAREN }, expect = 1))
)]
```

A gate may carry three opaque strings plus the citation of the source that justifies it:

```rust,ignore
#[config(
    since = v2,
    on = absent,
    code = "42601",
    message = "subquery in FROM must have an alias",
    hint = "For example, FROM (SELECT ...) [AS] foo.",
    cite = "gram.y REL_15_19, table_ref: select_with_parens opt_alias_clause",
)]
pub alias: Option<Alias>,
#[config(before = v2)]
pub alias: Alias,
```

`on = absent` says that the requirement belongs to the **absence** of a value, which is what a
newer configuration means when it makes something optional. It applies to an `Option<T>`
field, a repetition field, and a `#[presence(...)]` `bool` field. The two opposite predicates
give each configuration its own field type, exactly as two `keywords` entries do.

With `Requires` in `derives(...)`, a parsed value answers two questions:

```rust,ignore
let parsed = grammar::Query::parse_spanned(&mut input)?;

// The lowest configuration whose grammar accepts the value, and the span of the first
// construct in source order that sets it.
let minimum = parsed.minimum_requirement();

// The first construct, in source order, whose requirement is above a target older than
// this build. This is the construct that target rejects first.
let rejected = parsed.requirement_above(grammar::Configuration::V1.id());
```

Each answer is a `Requirement` with the gate's configuration, site, message data, citation and
the extent of the construct. An `arena_ast` grammar answers the same two questions with the
same two methods on its `ArenaParsed`, so a consumer reads the configuration, the construct and
the extent whichever storage the grammar declares. `Requires::minimum_requirement` and
`Requires::requirement_above` answer the same questions for a detached value and report no
span, because a span lives in the parse provenance and not in the value. A gate on a `tokens!`
entry removes its entry and records nothing: two same-named
lexical entries under opposite predicates are, by design, not distinguishable in a parsed
value. See the [design note](../docs/configuration-requirements.md).

`#[cfg(...)]` and `#[cfg_attr(...)]` keep working everywhere they work today, so a grammar
mixes both while it migrates. A `config` gate in a grammar that declares no
`configurations(...)` list is an error.

Some rejections a reference parser makes are not grammar shapes but a check over the set of
items a list holds. `#[reject(...)]` states them on the enum whose variants the list holds:

```rust,ignore
#[reject(
    pair(NotDeferrable, InitiallyDeferred),
    code = "42601",
    message = "constraint declared INITIALLY DEFERRED must be DEFERRABLE",
    cite = "gram.y REL_17_11 6114, ConstraintAttributeSpec",
)]
#[reject(
    pair(NotDeferrable, Deferrable),
    pair(InitiallyImmediate, InitiallyDeferred),
    code = "42601",
    message = "conflicting constraint properties",
    cite = "gram.y REL_17_11 6121, ConstraintAttributeSpec",
)]
pub enum ConstraintAttr { NotDeferrable, Deferrable, InitiallyImmediate, InitiallyDeferred }
```

Every repetition of that enum walks its items in source order, and the first item that a rule
refuses ends the parse with that rule's message data and the item's own extent. A pair is
unordered, a variant matches by name, and one variant repeated is admitted. `message` and
`cite` are required; `code` and `hint` are optional. Gate a rule with
`#[config_attr(BOUNDS, reject(...))]`.

`once(A, ...)` admits at most one item of a set: a second `A`, or `A` beside another member, is
refused. A `#[classify(...)]` declaration lets an item count as another label by the folded text
of its identifier field, and the text rules `one_of` and `not_in` refuse one item by that text:

```rust,ignore
#[classify(Named.name, fold = crate::ident::fold_name, text("path", Path), text("default", Default))]
#[reject(once(Path), message = "only one PATH value per column is allowed", cite = "...")]
#[reject(once(NotNull, Null), message = "conflicting or redundant NULL / NOT NULL declarations", cite = "...")]
#[reject(not_in(Named, "path", "default"), message = "unrecognized column option", cite = "...")]
pub enum ColumnOption { Path(Value), Default(Value), NotNull, Null, Named(NamedOption) }
```

`fold` is the consumer's function, `fn(&str) -> Option<impl AsRef<str>>`, because the consumer
owns its scanner's folding rules.

A struct takes text rules over one of its own fields. The struct is refused when it is reduced,
at the extent of the field, so a check that a `gram.y` action makes on one value needs no list:

```rust,ignore
#[classify(value, fold = crate::literal::float_precision_class)]
#[reject(one_of(value, "below_1"), code = "22023", message = "precision for type float must be at least 1 bit", cite = "...")]
pub struct FloatPrecision { pub value: IntegerLit }
```

The failure is a `ParseErrorKind::DeclaredRejection` carrying the rule's note:

```rust,ignore
if let Err(error) = grammar::Unique::parse_spanned(&mut input) {
    if let Some(note) = error.rejection() {
        eprintln!("{}: {} ({})", note.code().unwrap_or("-"), note.message(), note.citation());
    }
}
```

The value and arena parses accept and reject the same sources with the same note and the
same span. See the [design note](../docs/declared-rejections.md).

A `next_exclusion` matcher can also limit a numeric value. Write a pattern that
matches only the permitted values. For a longer value, the pattern matches only
a prefix, the next digit is excluded, and the lexer reports `RCA4004`. For
example, this pattern accepts `$0` to `$2147483647`:

```rust,ignore
Param => next_exclusion(
    pattern = r"\$0*(?:[0-9]{1,9}|1[0-9]{9}|20[0-9]{8}|21[0-3][0-9]{7}|214[0-6][0-9]{6}|2147[0-3][0-9]{5}|21474[0-7][0-9]{4}|214748[0-2][0-9]{3}|2147483[0-5][0-9]{2}|21474836[0-3][0-9]|214748364[0-7])",
    excluded = r"[0-9]"
),
```

Use `optional(TOKENS...)` inside the sole `#[tok(...)]` sequence for fixed
syntax that should be accepted but erased from the AST. Use a separate
`#[presence(TOKENS...)]` on an unqualified `bool` field when the AST must retain
whether the sequence occurred. Presence composes with the field's ordinary
attachment, including required syntax around `this`:

```rust,ignore
recursa::ast_node! {
    struct CreateMaterializedView {
        #[tok(CREATE, this, MATERIALIZED, VIEW)]
        #[presence(UNLOGGED)]
        unlogged: bool,
        name: Identifier,
    }
}
```

These optional sequences are non-empty, unnested, fixed-only, and selected
atomically. A partial prefix consumes nothing. Pretty reuses parsed source
syntax, emits a canonical presence sequence for a synthetic `true`, and omits
both a synthetic `false` and synthetic erased optional groups.

Closed lexical mechanisms live beside the token grammar. Declare an emitting
matcher in `matchers`, bind its same-named token
type with `#[lex(matcher)]`, or declare the same matcher vocabulary in `ignore`
for non-emitting input:

```rust,ignore
recursa::tokens! {
    matchers {
        DollarString => same_delimiter(opener = r"\$(?:[A-Za-z_][A-Za-z0-9_]*)?\$"),
        Number => next_exclusion(pattern = r"[0-9]+", excluded = r"[A-Za-z0-9_]"),
        MetaCommand => physical_line(prefix = r"\\[A-Za-z]+"),
    }
    ignore {
        BlockComment => nested(opener = "/*", closer = "*/"),
    }
}

recursa::ast_node! {
    struct Definitions {
        #[lex(matcher)]
        dollar: DollarString,
        #[lex(matcher)]
        number: Number,
        #[lex(matcher)]
        command: MetaCommand,
    }
}
```

The closed vocabulary also includes configurable operator runs. Arbitration
uses final byte extent, then exact fixed-token status, then optional explicit
`priority`; declaration order never decides a tie. A physical-line matcher
includes its LF, CRLF, or CR ending, or reaches EOF. Unterminated delimited and
nested regions produce opener-anchored lexical errors over the complete
opener-to-EOF range; generated `LexError::code`, `diagnostic_code`, and `anchor`
preserve their stable diagnostic identity.

A `same_delimiter` or `nested` matcher may opt into `unterminated =
to_end_of_input`:

```rust,ignore
recursa::tokens! {
    matchers {
        DollarString => same_delimiter(
            opener = r"\$(?:[A-Za-z_][A-Za-z0-9_]*)?\$",
            unterminated = to_end_of_input
        ),
    }
    ignore {
        BlockComment => nested(opener = "/*", closer = "*/", unterminated = to_end_of_input),
    }
}
```

When end of input arrives before the closer, the match succeeds instead of
failing: the token's text and span run from the opener through end of input,
exactly as a terminated match's token carries its own text and span. Omitted,
or authored on any other matcher, `unterminated` stays at today's strict
default. The option on a matcher with no closer, or naming any value other
than `to_end_of_input`, is a build error.

Authored lexer callbacks, post-lex hooks, and parser postconditions are not
supported. Source analysis reports their retired syntax with targeted stable
diagnostics; use closed matchers and named admissions instead.

Opt into exact whitespace and comment provenance by declaring named rules in
`trivia`. Regular expressions and the closed matcher vocabulary are both
supported:

```rust,ignore
recursa::tokens! {
    trivia {
        Whitespace => r"[ \t\r\n]+",
        #[comment(line)]
        LineComment => r"--[^\n]*",
        #[comment(block)]
        BlockComment => nested(opener = "/*", closer = "*/"),
    }
}
```

`#[comment(line)]` and `#[comment(block)]` declare a kind's matches comments, which
`TriviaKind::comment_style` reports. The provenance-aware renderers,
`Pretty::try_render` and its variants, keep every comment of a parsed value at its
anchor and regenerate the rest of the whitespace; see
[Pretty layout](../docs/pretty-layout.md#comments). An undeclared kind is whitespace.

Retained trivia never enters significant parsing, FIRST, or dispatch. Generated
`LexResult::trivia_gaps` and a complete parsed root view expose immutable
beginning, inter-record, and end gaps with exact text, checked spans, ordered
records, and grammar-local `TriviaKind` values. An empty or trivia-only source
still has one beginning/end gap. Grammars that use only `ignore` retain no
trivia sidecar.

An alternative lexer constructs the same public result through `LexBuilder`.
Each supplied token, error, or `append_trivia` record must use an exact
grammar-local kind and a source-bounded UTF-8 span, in global source order and
without overlap. Finalization preserves unrecorded source gaps verbatim and
never rescans them.

## Node declarations

An `ast_node!` invocation contains one or more structs or enums. Named, tuple,
and unit forms are supported; generated types keep their declared names in the
surrounding module. Handwritten implementations and ordinary Rust type aliases
stay outside the invocation.

| Declaration form | Meaning | Ordinary nested storage | With `arena_ast` |
| --- | --- | --- | --- |
| `T` | One child | `T` | `T` |
| `Option<T>` | Optional child | `Option<T>` | `Option<T>` |
| `boxed!(T)` | Explicit indirection | `Box<T>` | `ArenaBox<'input, T>` |
| `zero_or_many!(T)` | Zero or more children | `Vec<T>` | `ArenaVec<'input, T>` |
| `one_or_many!(T)` | One or more children | `Vec1<T>` | `ArenaVec1<'input, T>` |

The inner markers are fixed declaration syntax and require no imports. Import
or qualify the outer macro normally. Write `boxed!(T)` where the nested layout
requires indirection; generation does not insert boxes automatically. Concrete
storage containers are rejected inside declarations, including through aliases.

Boxing may appear at any layer. Ignoring boxes, the supported shapes are `T`,
`Option<T>`, either repetition marker, and `Option<one_or_many!(T)>`. Optional
zero-or-more lists and nested repetitions are not supported. Existing fixed-token
presence fields remain direct `#[presence(...)] bool` fields.

Omitted type and struct-field visibility defaults to `pub`; explicit restrictions
such as `pub(crate)` are preserved. Put documentation, derives, and grammar
attributes on their intended declaration, variant, or field inside the macro.
An outer `cfg` or `cfg_attr` can gate an entire invocation.

Omit lifetime parameters from declarations and semantic type references.
Generation adds one `'input` lifetime only where fields or storage require it.
For example, `Wrap<T> { value: T }` remains `Wrap<T>` and can be applied as
`Wrap<Name<'input>>`; an arena-backed list of `T` needs its own storage lifetime.
Handwritten Rust uses those generated signatures normally. Generic Node type
arguments must be explicit; defaulted Node parameters are not supported. Bounds
and `where` clauses remain ordinary Rust syntax and cannot name the inferred
declaration lifetime.

As with the previous authoring API, each generic Node needs at least one closed
application in the selected grammar, such as a field of type `Wrap<Name>`.

Node support is intrinsic. Other configured traits are opt-in through
`grammar! { ..., derives(Debug, Clone, Pretty), ... }`, with local additions in
`#[node(derive(...))]`. Use `#[omit(Clone)]` to suppress a configured
implementation when supplying your own. Ordinary Rust `#[derive(...)]`, including
third-party derives and their helper attributes, remains available inside the
declaration. Omitting a configured trait and deriving it through ordinary Rust
is valid; requesting both implementations without an omission is an error.
The old `#[node(omit(...))]` spelling is replaced by `#[omit(...)]`.

## Parse entry points

By default every generated Node has `parse`, `parse_spanned` and
`parse_without_spans` methods and a start state in the parse tables. A grammar
whose callers parse only a few Node types can list them:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    entry_points(Statement, Expr),
}
```

Only the listed Nodes, and the framing island of a grammar that declares
`framing(...)`, then get the parse methods, a `Parse` implementation and an
explorer root. Every other Node still parses inside them and keeps its other
capabilities. Each path must name a generated Node of the grammar. Fewer entry
points mean smaller tables and less generated code; see
[ADR 0016](https://github.com/freshtonic/recursa/blob/main/docs/adr/0016-declared-parse-entry-points.md).

## Document framing

With `explorer` enabled for both `recursa` and `recursa-codegen`, a grammar may
freeze an exact-source document partition at generation time:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    spans = mandatory,
    framing(
        island = Entry,
        boundary = SEMI,
        line = [MetaCommand],
        delimited = [RawBlock],
        payload(after = Entry::CopyFromStdin, terminator = "\\.")
    ),
}
```

`Entry::frame(source)` returns a `CompleteFrame` only when every island parses
strictly and every payload terminates. Complete islands expose `Parsed<Entry>`.
The first ordinary island, ownership, or payload failure instead returns
`FrameFailure::Rejected`: a `FrameRejection` names the failing island extent,
carries that island's strict parse diagnostics, and reports the framing cause
when the island itself parsed but lacked its boundary or payload terminator.
No strict value survives a rejection. Atomic raw regions and payload regions
provide exact text and spans but no AST conversion or `Pretty` capability.

`payload(after = ...)` must name a reachable variant of the framing island. It
is selected only after the complete strict island commits that variant; a COPY-
like token prefix cannot guess payload mode. The terminator is exact nonempty
single-line text and matches only at a physical-line start with an LF or CRLF
line ending. Payload data and the terminator retain distinct spans. See the repository's
[full framing contract](../docs/document-framing.md).

This is an excerpt from the
[compiled JSON grammar](https://github.com/freshtonic/recursa/blob/main/examples/json/src/grammar.rs).
Its companion
[public parse entry point](https://github.com/freshtonic/recursa/blob/main/examples/json/src/lib.rs)
shows grammar-local `lex`, `input`, and `parse_spanned` usage without depending
on generated file layout.

## Features

No features are enabled by default.

- `arbitrary` supplies facade support for configured generated `Arbitrary`
  implementations.
- `diagrams` supplies the matching facade capability for generated diagrams and
  renders them, with standalone SVG files, only while `cargo doc` runs.
- `explorer` exposes grammar-erased strict documents plus generated document
  framing. Strict parsing is the only source operation: `Adapter::parse`
  returns one complete document or structured diagnostics.
- `serde` supplies facade support for configured generated Serde
  implementations.
- `spans` makes ordinary parses retain occurrence provenance and enables
  exact-source framing. Generated parsers always expose `parse_without_spans`
  for an explicitly provenance-free parse.

Build-time diagram, Explorer, or spans generation also enables the same
feature on `recursa-codegen`.

## The Flat AST was removed

The experimental `flat` grammar flag, the `#[flat(...)]` attribute, the `flat = path` argument of
`#[validate(...)]` and the generated Flat AST types are gone: the Flat AST was not faster than the
arena AST. Each removed surface reports a migration error. Use `arena_ast` for a compact AST. See
[ADR 0015](../docs/adr/0015-remove-the-flat-ast.md).

## Public boundary

Use the facade's generated grammar APIs plus its public spans, parse errors,
parsed values and views, traversal traits, Pretty interfaces, and `Vec1` type.
The hidden `__private` module is exclusively a matching-version contract for
generated code.

Recursa uses Rust edition 2024 and requires Rust 1.88 or newer. See the
[API reference](https://docs.rs/recursa/latest/recursa/) and the
[compiled examples](https://github.com/freshtonic/recursa/tree/main/examples).
