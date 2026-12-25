# Using fjell-types 0.1.0-alpha.1 with an agent

A local number can identify several records. Make the full address part of the type before a record crosses an interface.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Key`, `Id`, `Location`, `Item`, `loads`, `dumps`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Use Key::new and child to derive the nested key. Match the ID variant before converting to wire text. Include numeric zero and a string that looks like a number in the test corpus.

**Skip it when appropriate.** An internal list of globally unique scalar identifiers has no owner to reconstruct.

**First test.** Feed the text "0" to a numeric contract. Reject it or keep it distinct under an explicitly mixed contract. A truthiness check that drops 0 fails.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell types for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Preserve typed IDs, nearest-first locations and strict envelope parsing. Keep database and HTTP dependencies out.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
