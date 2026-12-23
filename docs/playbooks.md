# Fjell types for Rust playbooks

## Change the component

1. Reproduce the change against fixtures/keys.json and fixtures/items.json.
2. Rebuild an entry by calling child twice. Check the token and both parent keys.
3. Try malformed events, reversed locations, duplicate properties and a number outside the safe range.
4. Re-encode an integer as an equivalent float inside a domain field. Compare the full snapshots.
   Check that a boolean, a different numeric value and a string still fail equality.
5. Before updating the corpus, verify the same value in both ports and the graph example.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
