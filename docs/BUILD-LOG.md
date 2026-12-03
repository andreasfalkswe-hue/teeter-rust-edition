# Build log

## R001 — 2026-12-03
Run 46999902568 success, both jobs. 4 Rust unit tests passed; 101×6 numerical comparisons, max error 6.938893903907228e-18. Capture: 147 meshes, 72 instances, 10 skinned meshes baked into static geometry, both original artists, 3 custom shaders skipped. Bevy WASM WebGL2 scene loads, nonuniform framebuffer. Actual screenshots downloaded and inspected: matching broad geometry/framing but severe underexposure, no shadow/lighting parity, static and not playable. Original floor region mean RGB 53.8/66.0/91.1, Rust 0.0/1.0/3.0. No claim of visual parity. Uncompressed WASM ~56.5 MB; optimize later, mobile performance not tested. Browser 404 observed; favicon now supplied (cause unconfirmed). No original changes.

## R001b
Exposure calibration (7 candidates) and regional color comparison added; use screenshot inspection before accepting a candidate. Numeric gate is diagnostic, not visual approval. No physics or art redesign. Continue shadow/lighting parity, then animated rig and full gameplay. No Pages deployment until diagnostic reviewed. Creator need not reauthorize.
