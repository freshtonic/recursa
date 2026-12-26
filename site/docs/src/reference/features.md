# Cargo features

No feature is on by default.

| Feature | `recursa` | `recursa-codegen` | What it adds |
|---|---|---|---|
| `spans` | Yes | Yes | [Source positions](grammar-settings.md#spans) in parsed values |
| `diagrams` | Yes | Yes | [Railroad diagrams](../how-to/diagrams.md) in `cargo doc` |
| `explorer` | Yes | Yes | The [local Explorer](explorer.md) and [document framing](framing.md) |
| `arbitrary` | Yes | | [`Arbitrary`](../how-to/random-input.md) in `derives(…)` |
| `serde` | Yes | | `Serialize` and `Deserialize` in `derives(…)` |

If a feature exists on both crates, turn it on for both.

`parse_without_spans` is always available, whatever features you use.
