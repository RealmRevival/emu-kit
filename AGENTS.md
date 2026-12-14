# Working instructions

Shared Rust workspace for Realm Revival game server emulators. Keep game-specific protocols, schemas and gameplay logic in the individual game repositories. See [`RealmRevival/.github/STANDARDS.md`](https://github.com/RealmRevival/.github/blob/main/STANDARDS.md) for organization-wide emulator conventions.

Run before pushing:
- `cargo fmt --all -- --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
