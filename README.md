<h1 align="center">Minecraft Rust Edition</h1>

<p align="center">
  A fast, simple, touch-first launcher for Android, built around a native Rust engine.<br>
  <b>Minecraft Rust Edition 26.3</b> &middot; Android ARM64 (arm64-v8a)
</p>

<p align="center">
  <img src="docs/screenshots/main-menu.jpg" width="100%" alt="Minecraft Rust Edition launcher: home screen with the menu tiles, resolution control and Play button">
</p>

## Highlights

- **Simple home screen.** Twelve labelled tiles (Profile, Worlds, Mods, Resource Packs, Shaders, Skins, Controls, Mouse, Accounts, Import ZIP, Settings, About) and one big button that reads **Download** until the game is installed, shows live progress while it installs, and becomes **Play** afterwards.
- **Resolution control on the home screen.** Lower or raise the game resolution in 5% steps (25% to 100%) or pick 50 / 75 / 100%; the real pixel size is shown.
- **First-run account choice.** Start with a **Microsoft**, **Ely.by** or **Offline** account; change it later in Accounts.
- **Two touch layouts.** Switch between **Java** controls and Pocket-Edition-style **MCPE** controls from the launcher, then fine-tune either in the Control Editor.
- **Built for weak phones.** Performance options for 1-2 GB devices, with every option kept individually switchable (see below).
- **Shader Packs, Resource Packs, Worlds, Mods and Import ZIP** in one place.
- **Skins and capes** for every account type.

## Screenshot

<p align="center">
  <img src="docs/screenshots/main-menu.jpg" width="760" alt="Home screen of Minecraft Rust Edition">
</p>

## Performance

All performance options live in **Options > Video Settings > Performance**. None is hidden behind a preset:
every option keeps its own switch and is saved on its own.

| Area | What it does |
|---|---|
| Vulkan FPS Engine+ | Greedy quad merging, cave chunk occlusion, zero-stutter mesh pool, off-screen entity skipping, smart frame pacing |
| Culling and budgets | Leaf, cave-sky and sign-text culling, entity and block-entity caps, distant-mob throttling, nearby-only shadows, chunk upload budget |
| Memory | Unused memory is returned every 60 seconds on Android; view distance is capped by the phone's RAM (8 chunks up to 1.5 GB, 12 up to 2.5 GB) |
| Dynamic resolution | Resolution scale, auto resolution and a thermal guard to hold frame rate when the phone heats up |
| Particles | Particles are off on Android; only the block-marker outline is kept |
| Animations | Mob, player and texture animations are **off by default** and come back with one switch (Video Settings > Animations) |
| Level of detail | Distant terrain up to 32 chunks, adjustable in one-chunk steps |
| Low-RAM start | First launch on a weak phone picks the lightest sensible defaults; Low-detail textures keep mob skins sharp |
| Compatibility | OpenGL ES fallback for GPUs where Vulkan is unreliable |
| Anti-Aliasing and block updates | Grouped with the rest of the Performance options |

**Video Settings** is organised as Performance, Shader Packs and Vibrations, with Animations last.
Vibrations (phone and controller feedback, including block breaking) is its own ON/OFF switch.

## Controls

- **Java Controls** and **MCPE Controls** buttons in the launcher's Controls tab; the choice is saved per profile.
- A touch **Control Editor** for moving, resizing and adding buttons.
- Virtual mouse with its own settings page.

## Install

1. Download the latest `Volt-Launcher-*-arm64-v8a` APK from the project's CI build or release page.
2. Allow installs from your file manager or browser when Android asks.
3. Open the launcher, tap **Download**, then **Play**.

Requires an Android phone with an ARM64 processor. On first start the launcher asks which account to use
(Microsoft, Ely.by or Offline).

## Build

The APK is built by the repository's GitHub Actions workflow (`android-apk.yml`). To build on a computer with the
Android SDK, NDK and Gradle 8.14 installed, `tools/android_build.py` compiles the Rust library, stages the assets and
runs Gradle for you (`gradle -p packaging/android -Pabi=arm64-v8a assembleDebug`). See
[`CONTRIBUTING_ANDROID.md`](CONTRIBUTING_ANDROID.md) for the full steps.

Signing keys and API keys are never stored in the repository. Release signing and the CurseForge key are supplied as
CI secrets (`HORIZON_CURSEFORGE_API_KEY` for the CurseForge key).

## Credits and licences

- Game engine: the open-source **Horizon** native Rust Minecraft client (see [`LICENSE`](LICENSE), [`NOTICE`](NOTICE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)).
- Launcher base: a fork of the MojoLauncher project; its licence terms apply.
- Minecraft is a trademark of Mojang AB / Microsoft. Minecraft Rust Edition is an unofficial project, not affiliated with or endorsed by Mojang or Microsoft, and it does not ship Mojang's game files; the game data is prepared on your device from your own copy.
- The screenshot shows the launcher's own interface.
