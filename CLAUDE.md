# pflow-native

Native (egui/eframe; wasm later) Petri-net editor and simulator on pflow-rs.

- `ARCHITECTURE.md` describes the structure.
- `FEATURES.md` is the plan of record: the parity matrix against pflow.xyz and sim.pflow.xyz, plus the phases. Update its Status column in the same commit as the code.

## Ground rules

- **Every action is a registry command.** `crates/core/src/commands/<namespace>.rs` holds them.
  - The app, CLI, control channel and MCP must not mutate `Session` fields directly. They call `Session::execute(id, args)`.
  - The app may *collect* arguments (file dialogs, text fields), then queue the command.
- **Nothing below `crates/app` depends on egui, eframe, winit or rfd.** `make wasm-check` must pass.
- **Firing goes through `pflow_metamodel::Model::enabled/fire`** (via `sim::Compiled`). Never reimplement the firing rule here.
- **The ODE goes through `pflow_solver`.** If a capability is missing in pflow-rs, add it upstream (FEATURES.md §D).
- **Data-producing commands store an `Artifact`** (`crates/core/src/artifact.rs`). Views render artifacts by kind, and `export.artifact` writes them out.
- **Undo is whole-snapshot.** Use `Session::edit` for document edits. A batch, or a macro played as a batch, is one undo step.
- **Never edit a file copied from pflow-xyz** (`pflow-xyz.lock`: the start screen's placement table, the examples and their questions, the plain answers, three example nets, and `petri-place.js` for its word lists). Change it there, then `PFLOW_XYZ=<checkout> scripts/pflow-xyz-files.sh sync`.
- **The start screen and the answer page (`crates/app/src/{start,answer}.rs`) use no modelling word**, except inside "What the engine said": `tests/start_screen.rs` reads what they paint.
- **Never write an answer's sentence here.** `core::answers` hands the engine's result to pflow-hosted, which fills pflow.xyz's `plain-answers.json`. Feature `answers` stays out of `crates/wasm`.
- **Queries and view commands set `journal: false`**, so they are not recorded into macros.
- **Anything that talks to pflow.xyz, sim.pflow.xyz or GitHub sits behind the `services` feature.** That covers commands, modules and app UI. The app and CLI turn it on by default, and `make build-offline` turns it off.

## Build & test

```bash
make test        # cargo test --workspace (core unit + command tests, CLI MCP stdio test)
make lint        # fmt --check + clippy -D warnings
make wasm-check  # core + app + wasm shim for wasm32-unknown-unknown
make wasm-shim   # crates/wasm → target/wasm-shim/ (.wasm + JS glue; needs wasm-bindgen-cli 0.2.129)
make wasm-budget  # target/wasm-shim's .wasm against pflow.xyz's size budget
make test-offline  # the build without the `services` feature (no pflow.xyz / sim / GitHub)
make screenshot  # regenerate docs/screenshot-sir.png
```

CI (`.github/workflows/ci.yml`) runs on every push to `main` and every PR: fmt, clippy `-D warnings` and tests on Linux, tests on macOS, and `wasm-shim` plus `wasm-budget`, all on the Rust version pinned there.

To build against a sibling `../pflow-rs`, copy `.cargo/config.toml.example` to `.cargo/config.toml`. Otherwise the pinned git rev in the root `Cargo.toml` is used.

This repo lives on workbit (the Mac), because the app needs a display to run and screenshot.
