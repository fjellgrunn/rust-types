[![Fjell Types · Rust. Primary and contained Items.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-types.jpg)](https://getfjell.com/types.html?language=rust)

[Field guide](https://getfjell.com/types.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-types) · [Connections](https://getfjell.com/architecture.html?language=rust#part-types) · [Playbook](https://github.com/fjellgrunn/rust-types/blob/30fabcb2547019050ce87bb88fb2a0e5c5b86843/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell types for Rust

> Choose this when a record needs its parent to be identified. Test entry `0` in two accounts and keep the two keys distinct.

**Source preview · Rust 1.89+ · Apache-2.0**

Primary and contained keys, managed events and immutable JSON Item snapshots.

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
- Related Fjell dependencies in this language — No Fjell prerequisites.
- The [component guide](https://getfjell.com/types.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-types)
