# Handover to Main Game — 2026-12-03

Creator requests stopping this chat's development after the current R002 repair and consolidating future Rust and main game work in the Main Game chat. Do not start a parallel competing port. No background assistant work. The current GitHub Actions run may finish independently.

## Protected lines
- Original: andreasfalkswe-hue/teeter-graphics-lab, reference 071D pinned at 9871d058bf5f5307cb1212f89ad94de5b266d5a7. Read only for Rust work. Original may continue its separate QA; retain 071D and previous versions. Do not replace original files or change shared dependencies.
- Full Rust/Bevy port: andreasfalkswe-hue/teeter-rust-edition, branch port/r002-motion, main 301d8947d768b8832581aec45552be4a1b6f898b. Continue from branch HEAD, not main or from scratch. No artistic redesign, simplifications, paid services or original player/Firebase writes. Full port and original both kept.
- Hybrid Rust Lab 002: original repo branch lab/rust-002 at 1a2a61c199327bc8fdf6bbaf957f8782239a01cd; run 47058133122. Three.js remains, numerical kernels in Rust WASM. Overlaps Rust Edition flight/twist/flex/arc, not its Bevy renderer. Reuse verified results; do not independently reimplement kernels twice. Check with Main Game chat before advancing hybrid; no changes made here to hybrid or original.

## Actual state
- R001 success run 46999902568; 147 captured meshes, 10 baked skinned meshes, original artists. Real Bevy WebGL2 renders static geometry.
- R001b success run 47049471418. Best measured exposure EV100 5.7; shadows and colors still differ; no visual parity. Main default 4.7; rig preview uses 5.7.
- R002 numerical success 47050473546 and 47056362655: 8 Rust unit tests, 968 x 18 channels, max error 5.684341886080802e-14.
- R002 original rig capture success 47056113075; 142 nodes, 426/426 channels, 12 skins, both artists; one real male hop, not a series or second artist hop. Run 47056362813 capture also passed, static arena separated; playback compiled but failed browser gate (no Bevy AnimationPlayer; HTTP 404 also logged).
- Inspected Bevy v0.16.1 Cargo feature definitions: "bevy_animation" alone does not enable glTF's bevy_animation feature. "animation" enables bevy_internal/animation => bevy_gltf?/bevy_animation. This is a concrete configuration defect; patch switches to "animation", adds cargo feature verification, disables optional asset metadata requests, logs HTTP URLs and player errors. Rerun pending; do not claim playback works until successful.
- No separate Codex review verified; no physical iPhone test, no live Bevy gameplay or public playable Pages build. Original repo untouched by these changes.

## Continue in one chat
1. Inspect latest Actions run at branch HEAD and job logs. If failed, diagnose/fix/retest without new permission within mandate. Verify actual skinned animation and screenshots (not just frame change); check both artists and garments. Current playback uses captured original poses, static camera/board, not live physics. Capture sampling was sparse under software rendering; improve determinism before visual motion comparison.
2. Keep hybrid and full port responsibilities explicit. Compare validated kernels rather than duplicating. Full Bevy port must implement actual input/phase/score/state and procedural pose pipeline; replay is a temporary validation tool, not final game.
3. Preserve dynamic CoG, lighting, morph, hair, original environments, menus, audio, replay and controller. Add fixed reference tests and physical iPhone check before claiming playable parity.
4. Work only in correct repo/branch; use pinned reference manifests, preserve 071D. Maintain brief logs and status. Original and Rust versions must both remain available. No further work from this chat after handoff.
