# Keywords as names

In SQL, many keywords are also valid column names. You describe this in Recursa with sets of
keywords. There is a small complete example in
[Use a keyword as a name](../how-to/keyword-names.md).

```rust,ignore
recursa::tokens! {
    categories { UNRESERVED, RESERVED }
    flags { bare_label }
    keywords {
        WINDOW => "WINDOW" in UNRESERVED + bare_label,
        ROWS => "ROWS" in RESERVED,
    }
    admissions {
        ColumnName = UNRESERVED + RESERVED,
        WindowName = ColumnName - { ROWS },
    }
}
```

- A **category** is a group of keywords. If a keyword has any of this information, it must be
  in exactly one category.
- A **flag** is an extra mark. A keyword can have any number of flags.
- An **admission** is a named set. Build it from categories, flags, keywords and other
  admissions, with `+` to add and `-` to remove. The name `keywords` means all keywords.

To let a token match the keywords in a set, name the set in `admits`:

```rust,ignore
#[lex(pattern = r"[A-Za-z_][A-Za-z0-9_]*", admits(ColumnName))]
pub text: NameText,
```

`NameText` now matches any name and any keyword in `ColumnName`.

It is a build error if a set refers to itself or uses an unknown name, or if you remove
something that wasn't in the set. Adding the same keyword twice is a warning.
