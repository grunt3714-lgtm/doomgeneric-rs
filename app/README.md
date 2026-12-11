# app/ — the playable frontend (task `playable-app`)

Not written yet. It will be its own Cargo project (not part of the `port/`
workspace), depending on `port/crates/doom` by path, and may use window and
audio crates. The engine itself stays safe Rust with no C (checked by
`scripts/checks/purity.py`); this app is not checked by any program.
