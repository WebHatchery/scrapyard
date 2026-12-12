# Scrapyard Planet TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Make the complete survival loop operable by touch.** Wire visible movement,
  repair/upgrade, held gathering, tutorial Continue, Pause, view switch, and system details through
  `src/ui/gameplay_input.rs`, `src/ui/ship_hud.rs`, and `src/ship/player.rs`. Support simultaneous
  movement/action where needed.

- [ ] **P1 — Finish menu and outcome input.** Make Settings, game-over recovery, victory, purchases,
  and next-run navigation work through release-based buttons with shared draw/hit bounds in
  `src/ui/ui_input.rs` and `src/ui/pause_menu.rs`.

- [ ] **P1 — Repair layout collisions.** Review pause options, Settings Back/footer, HUD, and
  routing panels with agent input at 1920x1080; fix reproduced clipping and inaccessible controls.

- [ ] **P1 — Report settings and save errors truthfully.** Handle discarded writes in
  `src/ui/gameplay_input.rs` and preserve slot-load errors through state setup. Announce success
  only after storage succeeds; keep retry/back available.

- [ ] **P1 — Honor and validate authored ship data.** Check dimensions, room/module IDs,
  connections, tutorial targets, upgrades, and contract multipliers before constructing the ship.
  The authored `player_start_room` is now used and checked; validate remaining layout fields and
  present recoverable loading errors rather than stopping at startup on invalid embedded content.

- [ ] **P2 — Move gameplay mutation out of input handlers.** Dispatch gathering, repair, power
  routing, tutorials, and settings as explicit actions with simulation time; isolate gameplay RNG
  from visual effects.

- [ ] **P2 — Reconcile data files with live combat.** Externalize remaining simulation constants,
  player/ship defaults, labels, room names, and tutorial copy; either wire the existing enemy/weapon
  assets into runtime rules or remove demonstrably unused definitions.

- [ ] **P2 — Finish the library and source cleanup.** Add an intentional library seam, migrate
  retained data/algorithm suites, split large HUD/action/world-render functions, and remove dead
  path-cache/tutorial helpers and blanket suppressions.

- [ ] **P2 — Make settings and instructions match reality.** Add persisted remapping through toolkit
  support, derive hints from active bindings, and remove the inactive music control in
  `src/ui/sound_manager.rs` until playback is implemented. Correct README/page copy for visible
  controls and automated exterior defense.

- [ ] **P2 — Verify escape and recovery locally.** Exercise power toggles, shortages, low-hull
  escape, salvage, failure/retry, and save/reload through agent input; consolidate only verified
  disposable/duplicate task captures into the documented verification location.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `menu` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
