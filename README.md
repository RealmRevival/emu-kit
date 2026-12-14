# emu-kit

Shared Rust server libraries for the [Realm Revival](https://github.com/RealmRevival) game server emulators.

## Crates

| Crate | Purpose |
| --- | --- |
| `emu-runtime` | Atomic listener startup, cooperative task drain, and managed process shutdown |
| `emu-assets` | Checked TSV row parsing and typed table contracts |
| `emu-testkit` | Loopback port reservations and bounded async assertions for headless integration tests |
| `emu-telemetry` | Opt-in named scope timing and CSV reports |
| `emu-reporting` | Manual playtest registers and datasheet coverage reports |
| `emu-gm-bridge` | Shared HTTP JSON wire contract for server status and GM command bridges |

## Usage

Depend on individual crates from a pinned Git revision:

```toml
emu-runtime = { git = "https://github.com/RealmRevival/emu-kit.git", rev = "<commit>" }
```

Cargo builds only the crates you reference.

## Verification

```powershell
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

Licensed under **AGPL-3.0-only**.
