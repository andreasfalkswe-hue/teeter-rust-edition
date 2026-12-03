# Port gates

- R001: actual Bevy renderer and Arena reference geometry/material export (snapshot only); verify original pinned hashes, capture screenshot and reference camera; port foundational Rust math, test against original JS values.
- R002: reuse actual rig and garment geometry/skin weights, skeleton mapping, individual profiles, body/height morph, hair and CoG render-only correction with continuous entry/exit. Compare reference pose transforms and frames for straight/tuck/pike/twist, both artists, 1–3 rotations, crashes and morph extremes.
- R003: full deterministic state machine, input timing, board flex, takeoff/landing/crash, transfer, twist, assist, score, 60s round. Same recorded input traces and events. Do not change mechanics to make a test pass.
- R004: Arena lighting/camera parity, Shibuya and Castaway geometry, dynamic population/traffic/weather, quality slider; menu/tutorial/audio/controller.
- R005: replay, seek, camera modes, export, isolated local profile/XP/PB. No writes to original Firebase or player storage. Test old replay compatibility with synthetic data before migration decisions.
- Final: full regression, physical iPhone (older models too), matched rendering settings, frame timing (median/p95/p99), startup, memory, input and visual review. Creator approval required for finished status. No invented FPS or visual equivalence.

R001 snapshots are a diagnostic milestone, not a simplification of the final scope. Missing effects are logged. Never publish a partial as completed game. Self-fix technical failures within Rust repo only; no new costs, no paid services, no original repo mutation. No background assistant execution; CI can run after a turn. Independent Codex task unavailable in current tool discovery; use review when actually available.
