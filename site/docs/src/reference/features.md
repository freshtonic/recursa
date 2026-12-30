# Cargo features

No feature is on by default.

| Feature | `recursa` | `recursa-codegen` | What it adds |
|---|---|---|---|
| `spans` | Yes | Yes | [Source positions](grammar-settings.md#spans) in parsed values |
| `diagrams` | Yes | Yes | [Railroad diagrams](../how-to/diagrams.md) in `cargo doc` |
| `explorer` | Yes | Yes | The [local Explorer](explorer.md) and [document framing](framing.md) |
| `arbitrary` | Yes | | [`Arbitrary`](../how-to/random-input.md) in `derives(…)` |
| `plausible` | Yes | | [`Plausible`](../how-to/random-input.md#samples-that-make-sense) in `derives(…)`, and the [`plausible`](https://docs.rs/plausible) crate as `recursa::plausible` |
| `serde` | Yes | | `Serialize` and `Deserialize` in `derives(…)` |

If a feature exists on both crates, turn it on for both.

`arbitrary` and `plausible` are mutually exclusive: turning on both is a compile error.

`parse_without_spans` is always available.
