# BLOCK Launcher: Update Changelog

Project: **BLOCK Launcher** (Android ARM64, Rust Edition 26.3)
Update date: 2026-12-18 · Branch: `arena/voice-chat-menu`
Application ID and signing key are unchanged: this build installs over the existing app.

> Honesty note: every item below was built by GitHub Actions. Nothing here was run by Claude on a real phone or a real server unless it says so. The Tecno Spark Go OpenGL fix was confirmed by the project owner on his own device.

## Highlights

### Automatic device renderer selection (new)
- **Low-end phones now start on OpenGL ES instead of Vulkan.** On Tecno, Infinix and itel phones (Transsion brands) the launcher picks OpenGL ES the first time it opens. Their Vulkan drivers were the cause of a black screen followed by an instant close.
- **Self-healing start.** If a start ends before the first frame is drawn, the next start switches to OpenGL ES by itself and shows a notice. The player can choose Vulkan again in Settings.
- Confirmed working by the owner on a Tecno Spark Go (4 GB RAM): the launcher opens and downloads normally.
- Known limits: the Transsion default applies only the first time the launcher runs; force-closing the game while it is still loading can also trigger the OpenGL switch (switch back in Settings).
- Commit: `a47da2a54`

### Voice chat is back (without Replay)
- Voice settings and groups restored as before, in the grey/white look of the app settings.
- Own-voice-only capture: the microphone gate uses RNNoise voice detection and a "near voice" level check, so background voices and game sound are not sent. Not verified in real use: tune **Mic Threshold** in the Setup Guide.
- The microphone stays **red until the voice link to a server is connected**; green only when connected; a small badge shows muted / unmuted / talking. All icons are our own artwork.
- Commits: `3ffb63675`, `d45c78a3c`

### Server plugin Block Voice 21.1.0
- Stricter default clean-up: noise gate `snr-db` 7 → 9, background voices `dominance-db` 15 → 12.
- New commands: `/voltvoice status`, `reload`, `version`, `help`.
- BLOCK LAUNCHER branding in `plugin.yml`, `config.yml` and the README.
- Plugin name, UDP protocol and channel `volt:voice` are unchanged: old and new launcher builds work with it.
- Commit: `80191841b`

### App name
- The app is shown as **Block Launcher** on every channel (the "Debug" suffix is gone). The applicationId is unchanged. Commit: `637b9ffd6`

## Earlier changes in this release line (since 2026-12-08)
- Maps page: ZIP world import and CurseForge worlds search/download; the CurseForge key comes from the repository secret and is split and masked at build time (never printed). `68b3b46b6`
- README rewritten with a professional layout, main-menu screenshot and Gradle build commands. `8e5efdf07`, `29b428171`
- Mods browser: native mods say plainly they will not run unless compiled in. `2696e4434`
- Touch controls: direct Shift button, Shift latch survives the inventory. `95ffa565d`
- FPS Setting reduced to Boost and Visuals. `08ffaa04d`
- UI text says Rust Edition. `11ae1ecdb`
- Settings: Dynamic Lights, Full Bright, joystick Auto Sprint and Lock. `9c14b1f94`
- Menu player: 14 3D animations in total. `0dd8a0306`

## Dependencies added in this update
Rust crates (via the voice restore): `chacha20poly1305` 0.10 (already locked at 0.10.1), `nnnoiseless` 0.5.2 and its new transitive crates. Full list with checksums: see the separate `DEPENDENCY_AUDIT_REPORT.md` delivered to the owner.
No secrets or API keys are stored in the repository.
