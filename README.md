# TEETER Rust Edition • 0.71D-R001

**Status: implementation in progress; first visual/physics milestone, NOT a playable port.**

Creator's mandate: reproduce the existing 0.71D, not redesign it. All writes are confined to this repository. Original source is a read-only reference, pinned at commit `9871d058bf5f5307cb1212f89ad94de5b266d5a7`. No original files, Firebase, shared dependencies or records may be changed. No new paid services.

[Reference manifest](docs/REFERENCE.md) · [Port plan and acceptance](docs/PORT-PLAN.md) · [Actions](https://github.com/andreasfalkswe-hue/teeter-rust-edition/actions)

R001 builds an actual Bevy WebGL2 renderer, imports a captured Arena 071D mesh/material snapshot with the actual posed characters, and ports foundational numerical functions to Rust. The snapshot is static (not rigged gameplay); lighting and material parity require comparison. No JS original game is shipped as a Rust substitute. The original source is checked out only in ephemeral CI. R001 must not be marked playable. Subsequent versions port rig/clothing/morph/hair motion, physics/input/scoring, other environments, menu/audio and replays, using reference-driven regression gates.

Build: `cargo test --lib --no-default-features`; CI extracts assets and compiles the browser renderer. See workflow for reproducible steps. Do not treat compilation alone as visual or physical-device verification.
