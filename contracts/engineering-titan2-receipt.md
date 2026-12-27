# Receipt: titan2 hierarchy leg overlay (2026-12-27)

Tests: 9/9 titan tests green (cargo test --lib titan).
New: src/titan2.rs (171 lines). First production use of hierarchy.rs.
Gait: anti-phase hips/knees, positive-Z forward (measured in python
replica + stills). Fixed en route: knee sign, double root-shift in
titan_feature_meshes (prod bug caught by test), dormant-fold assert
corrected to hip-relative lift (measured -3.49 vs -3.64).

Stills evidence/ (1280x720, llvmpipe phone preview only):
- frame_006000 Act III: swing shin reads forward of body, step readable.
  Honest flaw: far-leg shin emerges past silhouette and reads detached
  at this camera; legacy planted legs still visible under it.
- frame_002700 Act II: cyan shin tiles visible; pillar still bisects
  body (Art Director correction pending, camera work not in this contract).
- frame_012000 Act IV: overlay feet visible at threshold.

Kill switch: titan2_enabled() in titan2.rs. Off = v1 feature meshes.
