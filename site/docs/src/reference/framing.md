# Document framing

Some documents mix parts that your grammar describes with parts that it doesn't. An example is
a SQL script with client commands and raw data between the statements. Framing splits such a
document into parts and parses the ones that belong to your grammar.

Framing needs the `explorer` and `spans` features on both `recursa` and `recursa-codegen`.

## Declare it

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

| Setting | Meaning |
|---|---|
| `island` | The node to parse, again and again. In the example, one SQL statement |
| `boundary` | The token between islands. It isn't part of the node |
| `line` | `physical_line` [matchers](matchers.md) for lines that aren't parsed |
| `delimited` | `same_delimiter` or `nested` matchers for regions that aren't parsed |
| `payload(…)` | Raw data that follows one variant of the island |

`payload` is optional. The data starts after a complete island of the variant in `after`. It
ends at a line that contains only the text in `terminator`.

## Use it

```rust,ignore
match grammar::Entry::frame(source) {
    Ok(document) => {
        for entry in document.typed_islands() {
            // `entry` is a Parsed<Entry>.
        }
    }
    Err(failure) => {
        // The first part of the document that couldn't be parsed.
    }
}
```

`frame` succeeds only if every island parses and all raw data ends correctly. The last island
doesn't need a boundary after it.

On success, `parts()` returns every part of the document in order, including the gaps between
islands. Together, the parts contain every byte of the source exactly once.

## Errors

`frame` returns one of two errors:

- `FrameFailure::Rejected` is the usual one. It has the position of the first island that
  failed, and its parse errors. Later islands aren't parsed.
- `FrameFailure::Fatal` means that something is wrong with the generated code, not with the
  document.

| Code | Meaning |
|---|---|
| `RCA5001` | The raw data has no terminator |
| `RCA5002` | An island is complete, but there is no boundary before the next text |
| `RCA5090` | An internal error |

## Positions

Positions are always relative to the whole document. `Parsed::source()` returns only the text of
one island, so use `Parsed::local_source_range(span)` before you index into it.

## Boundaries inside other text

A boundary token inside a string, a comment or a nested structure doesn't end an island. The
island ends at the first boundary where the text before it parses completely.
