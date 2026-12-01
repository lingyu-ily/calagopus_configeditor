# Verification — 1.0.0

Test target: local Calagopus Panel 1.2.2 source checkout on Windows. The plugin was copied into its extension workspace for compilation. Automatic approval review blocked removal of this test copy, so `backend-extensions/ily_gfs_configeditor` and its entries in `Cargo.lock` and `frontend/pnpm-lock.yaml` remain in the local test checkout. No production panel, database, Wings node, or game server was changed.

| Check | Result |
| --- | --- |
| `cargo test -p ily_gfs_configeditor --lib` | 6 passed |
| `node --experimental-strip-types --test frontend/src/visual.test.mjs` | 6 passed |
| Frontend `tsc -p .../frontend/tsconfig.json` | Passed |
| Calagopus frontend `pnpm build` | Passed |
| `cargo fmt --package ily_gfs_configeditor -- --check` | Passed |
| Calagopus 1.2.2 extension archive parser, `validate`, version check, migration extraction, and backend/frontend extraction | Passed |

The visual tests cover comments and CRLF preservation, INI sections, duplicate keys, inline comments, unsupported CFG commands, canonical JSON, and unsafe values. Rust tests cover path and admin input validation, file permission requirements, symbolic links, virtual entries, size limits, and content fingerprints.

The local panel checkout has no `.env`, PostgreSQL command or Docker service, so live database CRUD, migration execution, and Wings read/write were not exercised. Run a full installation and edit/save smoke test on a nonproduction panel before deployment.
