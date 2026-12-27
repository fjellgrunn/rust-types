# fjell-types · Rust

Represent an Item and its ancestors with typed Rust values. Constructors and JSON conversion return a Result for invalid input.

[Source preview 0.1.0-alpha.1](https://github.com/fjellgrunn/rust-types/tree/30fabcb2547019050ce87bb88fb2a0e5c5b86843) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Construct a record key

An Item is a record with a key, event metadata and application fields. Account `A` can contain entry `0` while account `B` also contains entry `0`. Resolve an entry by its typed ID and its entire ordered parent path. Keep numeric `0` distinct from text `"0"`.

**Public API** · `Item`, `Key`, `Id`, `Location`, `loads`, `dumps`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-types = { git = "https://github.com/fjellgrunn/rust-types", rev = "30fabcb2547019050ce87bb88fb2a0e5c5b86843" }
```

[API reference](https://getfjell.com/types.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-types) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-types)

## Implementation details

Build keys from the root toward the leaf. A primary key needs a kind and an ID.
A contained key carries one to five locations in nearest-parent-first order.
A reference points to a separate Item. The portable token includes the type of every ID.
Numeric zero is valid and differs from the string "0". Wire event times use UTC milliseconds.

The parser checks structural invariants at construction. Use the separate validation component
to check relationships across a batch. See the [wire profile](docs/contract.md) for details.

## Try this checkout

```sh
cargo test --locked --all-features
```

```rust
use fjell_types::Key;

fn main() -> fjell_types::Result<()> {
    let account = Key::new("account", "acct-7")?;
    let statement = account.child("statement", "2026-11")?;
    let entry = statement.child("entry", 0)?;
    assert_eq!(entry.parent(), Some(statement));
    Ok(())
}
```

## Component boundary

- Cargo crate `fjell-types` exposes `fjell_types`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related libraries · No Fjell prerequisites.
- The [component guide](https://getfjell.com/types.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-types)
