# BLOCK Launcher: Update Changelog

Project: **Minecraft Rust Edition launcher** (Android ARM64, Minecraft Rust Edition 26.3)

## Update 2026-12-23 (x): simple launcher UI, first-run account choice, resolution, intro removed

- **Intro removed.** No intro film, no skip button, no intro sound, and the **Intro Link** feature is gone everywhere (the install gate, the home tile, the Settings rows, the MP3 importer). The launcher now opens straight to the home screen. The two intro source files (`intro_sound.rs`, `intro_track.rs`) and the Android audio code for them were deleted.
- **AI picture menu removed.** `menu-art.jpg`, the bundled Minecraft-scene wallpaper, the "Menu design" switch and the Rift gate / World sky switches are gone.
- **New simple home screen** (own design, no Minecraft theme, flat dark panels, one accent colour): title and account on top, a grid of 12 labelled tiles (Profile, Worlds, Mods, Resource Packs, Shaders, Skins, Controls, Mouse, Accounts, Import ZIP, Settings, About), a big PLAY / DOWNLOAD GAME button, and the game resolution card. Same layout on landscape and portrait. The bottom navigation bar and the other pages use the same flat style (the pixel-block widget style is switched off).
- **First run asks which account:** Microsoft, Ely.by or Offline. Choosing one opens Accounts on that tab to finish the sign-in or name; the question is asked once (`account-setup.done`).
- **Resolution from the home screen:** minus / plus (5% steps, 25% to 100%) and 50 / 75 / 100% buttons, with the real pixel size shown. It uses the existing whole-frame resolution (`render_scale`), applied at once and saved.
- **Name:** "Minecraft Rust Edition" in the launcher title, the game's title screen and the about line (was "Block Edition").
- A custom wallpaper picked in Settings still works; without one the background is plain.
- Tests: 4 new/updated layout tests (every tile on screen, none overlapping, account choice fits 5 screen sizes). Preview PNGs rendered on the host from the same drawing code.
- Not run on a phone; Android-only code compiles on CI only. The unused `symphonia` (MP3) dependency is still listed in Cargo.toml.

## Update 2026-12-21 (w): Animations switch (off by default), mob eyes, final tidy

- **Video Settings > Animations** (new, the very last entry, after Vibrations): **OFF by default**. OFF = mobs and players hold their rest pose (heads still turn to look) and animated textures (water, lava, fire, portal) stay on one frame. ON = every animation comes back exactly as before. Saved as `voltAnimations` in the extras file; applied at start and when changed.
- **Mob eyes fixed (cause found in code, not yet seen on a phone):** Low-detail textures (switched on automatically for weak phones and after the OpenGL ES fallback) sampled every texture layer down to 16 px, and the mob skins share that array, so eyes and faces were erased. The limit is now 64 px (the size of a vanilla mob skin). Low-detail still stops texture animations and shrinks big resource-pack textures, but mob eyes stay. If your eyes are still missing after this build, tell me which mobs.
- Optimisation: with Animations off by default, no mob or player pose maths and no texture re-uploads run per frame; particles stay off on Android; memory trim every 60 s; view-distance cap by RAM (all from update p).
- Tests: structure test updated (Animations last, Vibrations before it). Failing tests that already failed before: two GPU tests (no GPU in the sandbox) and the shield/brush pose tests.
- Not run on a phone; Android-only code compiles on CI only.

## Update 2026-12-21 (v): menu design switch, fit, Sodium dark UI check

- **Settings > Menu design: New / Classic.** New (default) shows your menu picture on the home screen and, dimmed, behind every other page. Classic brings back the old home and the old wallpaper. A wallpaper you picked yourself still wins over the new backdrop. Saved in the launcher config.
- **Fit:** the menu picture is shown whole and centred; on screens wider than 16:9 it is enlarged by up to 8% (cropping at most 4% of the top and bottom, the buttons stay inside) so it fills more of the screen, and the darkened side copy shows only in the bars that remain on very wide screens.
- **The other pages were not redrawn** with new plates: they use the new backdrop and your accent colour, the controls themselves are the launcher's own.
- **Sodium dark UI:** not added. Sodium's own GitHub (CaffeineMC) has no dark-UI pack, the sandbox cannot reach Modrinth (blocked), and a GitHub search found no pack. Sodium's menu is Java code and cannot be patched into this Rust engine. A Modrinth resource pack edits Mojang's GUI textures, which the repo must not hold; you could still install one yourself through the in-game Resource Packs screen. Compatibility with 26.3: Unverified.
- Android-only code compiles on CI only; not run on a phone.

## Update 2026-12-20 (u): your picture is the main menu

- The picture you sent is now the launcher's main menu itself (`menu-art.jpg`, 1280x720, bundled). It is drawn whole (never cropped) and centred; on screens wider than 16:9 the side bars show a darkened copy of it. Tap areas sit exactly over its buttons: Worlds, Mods, Shaders, Controls, Accounts, Import ZIP on the left; Settings, Resource Packs, Virtual Mouse, Intro Link, About on the right.
- The picture's "Play" plate is covered by a live button: **DOWNLOAD** when the game is not installed, **RETRY** after an error, a progress bar while installing, **PLAY** when it is installed. The sample "Player / Online" chip is covered by the real account chip (tap = Accounts).
- The picture has no plates for Skins and Create Profile, so two small buttons, **Skins** and **Profiles**, sit under the player chip. **About** shows the launcher version and engine as a status line (there is no About page yet).
- The other pages (Worlds, Mods, Shaders, Controls, Accounts, Settings...) keep the launcher's own design over the old wallpaper; they were not redrawn to match the picture in this update.
- Honest note: the picture shows Mojang's Steve character and a creeper-face logo. It is bundled as you asked, but it is not mine to license; check this before the repository or the APK goes public. Portrait phones: the picture is shown small in the middle, buttons still line up.
- Android-only code compiles on CI only; not run on a phone.

## Update 2026-12-20 (t): new main menu, new account design, new 3D orb intro

- **Main menu (landscape phones)** follows your reference: BLOCK logo top-left, player chip top-right, a column of buttons on each side, the big button in the middle. It says **DOWNLOAD** when the game is not installed (RETRY after an error, a progress bar while installing) and **PLAY** when it is. Left: Worlds, Mods, Shaders, Controls, Accounts, Import ZIP. Right: Settings, Resource Packs, Virtual Mouse, Intro Link, Skins, Create Profile. The player model stands above the button. Portrait phones keep the single column.
- The reference picture (Steve, the dog, the AI castle art, the creeper-face logo) was **not** copied: it contains Mojang's character and an AI-made image, and the repo must not hold Mojang assets. The menu uses the launcher's own world and buttons. **About** is not in the menu because the launcher has no About page yet; Skins and Create Profile took its place so nothing was lost.
- **Account creation redesigned:** the Accounts card is now "Create Account" with a short hint, and the Offline form shows a live preview tile with the first letter of the new name. Same actions as before (Create / Switch, Rename, Ely.by, Microsoft).
- **New 41 s intro (3D, no Minecraft):** a glowing sphere with turning meridians rises, a spinning wireframe cube locks round it and cracks of light grow, the screen shakes, then it bursts; the BLOCK logo and title come out, a tall dark horned figure (original design, not a Mojang character, not Herobrine) walks in, the logo charges and knocks it apart, then the title card with a turning cube and the feature lines. Fade out at 41 s. No Lamborghini or real-brand content. Music beats are not re-synced: the burst is at 17.8 s as before.
- Everything is drawn from rectangles by the launcher; a frame stays under the existing vertex budget test.
- Not run on a phone; Android-only UI code compiles on CI only.

## Update 2026-12-20 (s): intro only on a fresh launch, MCPE controls

- **Intro:** returning from a game to the launcher no longer replays the intro (it was re-armed on every return). It plays only when the launcher is opened fresh.
- **MCPE controls:** Launcher > Controls now has two buttons, **Java Controls** and **MCPE Controls**. MCPE is the earlier Pocket Edition style stock layout (joystick on the left, attack / use / jump / sneak / inventory cluster on the right, hotbar on top), restored from the layout the engine already shipped; Java is the current Pojav-style default. The choice is saved per profile and kept on restart; the active layout is shown at the top of the tab. The Control Editor can still edit either.
- Not copied from any website: the layout is the engine's own earlier stock layout, so it may differ in small details from Mojang's Pocket Edition. Unverified against the real MCPE layout.
- Android-only UI code compiles on CI only; not run on a phone.

## Update 2026-12-20 (r): Video Settings restructured (Performance / Shader Packs / Vibrations)

All changes are inside the game's own Options > Video Settings, not the launcher UI.

- **Performance** now holds every individual option of the old Boost pages (resolution and telemetry, Vulkan FPS Engine+, performance mods with live sync, connected textures / foliage / 3D items, visual mods and lighting) plus Anti-Aliasing (moved from Advanced) and the chunk-builder / block-update rows. Each row keeps its own control and its own saved setting.
- **Boost Profile selector removed** (Balanced / Performance / Low presets and Auto-Optimize rows). Every individual option stays. The preset code remains internal only (the first-run Low-RAM default on Android still uses it).
- **Shader Packs** (new page): the Volt shader switch, external shader packs button, profile/reset and all BSL / Complementary shader controls, moved from the old FPS Setting page.
- **Vibrations** (new page, always last): one independent ON/OFF switch, saved in the controller settings file. On Android it now also works for touch play (it used to require a gamepad in use), including block-breaking feedback.
- **FPS Setting / FPS-Rendering category removed**: the Options button is gone, the title-screen button now opens Video Settings, and the other entry points (pause menu, startup menu) open Video Settings too. No functionality was deleted; the old Volt pages are no longer reachable from the UI.
- Tests: a new structure test (Vibrations last, no Boost Profile row, Shader Packs not empty, Performance rows kept); the old navigation tests updated. Two wgpu GPU tests fail in the sandbox (no GPU), unrelated.
- **Sodium "Black & Transparent UI": NOT integrated.** No single original pack by that name was found. Closest candidates are the MIT-licensed, archived "Sodium-Like Translucent GUI" (built for Minecraft 1.20.5-1.21, based on "Dark Transparent GUI") and similar packs. They edit Mojang textures, target other versions and need a GUI-translucency mod, and the sandbox cannot download them. Shipping them would risk the "never commit Mojang's files" rule. Licence and 26.3 compatibility: **Unverified**.
- Not run on a phone; Android-only code compiles on CI only.

## Update 2026-12-20 (q): corrections to the performance build

- **Mob and player animations are back** exactly as vanilla (view bobbing too). They were switched off by mistake in update p.
- **New "Animations" switch**, the last row of Options > Video Settings (Optifine style): it turns the animated textures (water, lava, fire, portal and similar) off and on. It uses the existing Animated Textures setting, so nothing is duplicated. Mobs, players and blocks keep their own animation.
- **Bare Bones pack removed.** Textures are the default ones again (the Settings switch and the Resource Packs chip are gone).
- **LOD Distance** (the Distant-Horizons-like setting) now stops at **32 chunks** and goes up **one chunk at a time** (0 = off, 1, 2 ... 32). The old 64..1024 steps are gone; saved values above 32 are clamped to 32; the "Distant horizon LOD boost" auto value is capped at 32 as well.
- Particles: all visible particles stay off on Android (including TNT blast smoke); the block marker stays.
- 60 s memory cleanup and the 8 / 12 chunk view-distance cap for 1-1.5 GB / up to 2.5 GB phones from update p are kept.

## Update 2026-12-20 (p): performance build for 1 GB / 2 GB phones

Audit result: the engine already had a large optimisation system (Volt Boost presets incl. Low-RAM Rescue, entity/item/block-entity caps, tick ranges, chunk upload caps, frustum priority meshing, cave occlusion, smart frame pacer, thermal guard, memory saver). Nothing was duplicated; the changes below tighten it for Android.

- **Particles:** on Android every visible particle is disabled in the particle engine (`particles.rs`, `set_visible_particles_off`): nothing is created, simulated, uploaded or drawn (block, explosion, weather, ambient, water, mob, firework, emitters). Only `block_marker` (the invisible-block indicator for barrier/light blocks) is still made, so that function keeps working. "Invisible Particle" was interpreted as this marker; tell me if you meant something else.
- **Animations:** on Android mob and player model animation holds the rest pose (legs, arms, tails, idle motion, swings; heads still turn), the Not Enough Animations / gesture layer is skipped, animated block textures stay still, and view bobbing is off (`mobs/anim.rs`, `game/options.rs`, `game/fov.rs`). Not covered: keyframe-driven bosses (warden, sniffer, camel and similar) still play their own animation, the launcher's own UI transitions, and the new intro film.
- **Bare Bones texture pack (built-in):** new setting (default ON): every block texture is flattened to its own average colour at 16 px with transparency kept, animation stays off. It is generated from the textures the game already has, so no pack file is shipped (the original Bare Bones pack is Mojang's and cannot be committed). Toggle: Settings > "Bare Bones texture pack (built-in)" and a chip at the top of the Resource Packs page. Takes effect on the next Play. It is not an entry inside the in-game pack screen.
- **Memory:** unused memory is handed back to Android every 60 seconds (always on Android, was 30 s and only with Memory Saver).
- **Chunks:** on phones with up to 1.5 GB RAM the view distance is capped at 8 chunks, up to 2.5 GB at 12; chunks beyond it are not requested (existing streaming unloads outside the radius).
- Existing pre-existing failing test: `mobs::anim` shield/brush pose tests fail on the untouched tree too.
- Not measured: no FPS, RAM or temperature benchmark was run (Android-only, CI builds it); expect gains but numbers are **Unverified**.

## Update 2026-12-20 (o): the original intro is back, now with the Minecraft world being destroyed

- The original BLOCK intro (night sky, the cube built from flying pixels, lightning strike, dawn, title, feature lines) is the intro again, still exactly 41 s and synced so the strike lands where the music gets loud (about 17.8 s). The cinematic black-hole intro stays in the code (`cinematic_scene`) but is not used.
- New: a blocky Minecraft meadow (grass, dirt, stone, trees) sits at the bottom. While the strike charges the ground shakes and glowing cracks spread; at the strike every block is flung apart, tumbles and falls away with dust and embers, and the dawn landscape rises where the world stood.
- Sky and cube colours now come out as designed (night navy, purple cube, orange dawn): the old colour mixer swapped red and blue.
- Music, Intro Link gate, SKIP button and credit line unchanged.

## Update 2026-12-20 (n): intro fix - no black box, black hole bursts with the title

- The app icon had an opaque dark square background that showed as a big black box behind the logo: it is now transparent (`app_icon.png` rebuilt from `launcher_icon.png`, only the cube and bolt remain).
- The square four-line "frames" around the hole are now round rings of dots.
- When "BLOCK LAUNCHER" arrives (28.1 s) the black hole bursts: it collapses in about one second with a shockwave ring and sparks, the rings vanish with it and the top/bottom bars slide away at the same moment.
- Total length is still 41 s. Android-only code unchanged since the last successful CI build; this change is Rust drawing code and one PNG.

## Update 2026-12-19 (m): new cinematic 41-second intro, "Please install Intro Link" screen

### New intro animation (same pixel-art look, new motion)
- Day to night in one smooth move: a bright day with birds, the sun sinking, birds gliding down to the horizon and vanishing, dusk colours, then a starry night with lantern lights and an aurora.
- A black hole opens in the middle of the sky (rotating light, orbiting particles, bent-space rings) and grows; the **real BLOCK Launcher app icon** rises out of its centre with a soft glow and zoom.
- "BLOCK LAUNCHER" zooms in with a subtle glow; then the black hole and logo close, a full-screen glow flash swells and melts away while the real launcher menu shows through (no black frame).
- The whole intro is exactly 41 seconds (the length of the intro music); big moments are placed on the beat grid (about 118 BPM) and the loud onsets measured in the track.
- New: `crates/horizon-client/src/app_icon.png` (192x192 downscale of `launcher_icon.png`), `Ui::app_icon`.

### Intro Link gate
- The MP3 is **no longer inside the app or the repository** (`android/intro-song.mp3` deleted, `include_bytes!` removed).
- Until an intro link is installed, the launcher shows **PLEASE INSTALL INTRO LINK** with **IMPORT LINK** (opens the Android file picker; the file must decode as MP3, max 40 MB, and is stored in the app's private storage) and **BACK** (closes the launcher). Neither the intro nor the main menu opens before that. After a valid import the intro starts by itself.
- Menu button renamed "Intro Link"; settings row "Import intro link" (shows Installed/Missing); "Custom intro song" and "Use built-in intro sound" rows and the first-run "DOWNLOADING MUSIC" screen removed.
- README credit updated (MP3 offered through the GitHub release page, unmodified).

### Limits
- Android-only code is compiled and tested by the GitHub Actions build; it was not run on a phone by the assistant.
- The intro/beat sync was designed from measured loudness and beats, not by listening.
- The git history of this private branch still contains earlier song files: clean it before making the repository public.

## Update 2026-12-19 (l): first-run music setup in private storage, SKIP button

- **First start:** before the first intro a screen "DOWNLOADING MUSIC - PLEASE WAIT - MP3" shows a progress bar while the intro track is set up. As chosen by the owner, the track stays inside the APK (no download link needed, works offline); this step copies it once into the app's private internal storage (`files/.block-intro-track`: hidden name, no .mp3 extension, in the app's own protected folder, so no file manager or gallery lists it). Later starts skip the screen. If the copy fails, playback uses the copy inside the app; if there is no track, the built-in score plays.
- The intro plays the track from that private file (decoded in the app, streamed through AudioTrack).
- **SKIP button:** a small SKIP button in the top-right corner during the intro (and the setup screen) ends it at once and stops the music. The rest of the screen still ignores taps. Applies to launcher open and return from the game; Play still launches directly.
- Limits: Android code is compiled only by GitHub Actions; not run on a phone by Claude. "Downloading" is a local copy from the APK, not an internet download.

## Update 2026-12-19 (k): the bundled track is decoded inside the app and plays through AudioTrack

- The previous fix still did not play the track on the owner's phone (the built-in score played instead). Because the exact failure could not be seen without a device log, the bundled MP3 is no longer played through a cache file and Android's MediaPlayer. It is now decoded inside the app with a pure-Rust decoder (`symphonia`, MP3 feature, new module `intro_track.rs`) and streamed through AudioTrack, the same path the built-in score uses, which is known to work on the phone. The MP3 file itself is unchanged.
- The track plays once, from the start, together with the 41-second intro (fade-in 1.5 s, fade-out over the last 4 s). A song chosen with "Custom intro song" still plays through MediaPlayer.
- New dependency: crate `symphonia-bundle-mp3` 0.5.5 (feature `mp3` of symphonia 0.5, which the project already used for Ogg); Cargo.lock +14 lines.
- Tests: the real track decodes to 44.1 kHz stereo, about 41 s, non-silent; garbage input is rejected.
- Limits: the Android playback code compiled only on GitHub Actions; not run on a phone by Claude.

## Update 2026-12-19 (j): fix - the bundled intro track now actually plays

- **Bug fixed:** the app's cache folder was looked up on the audio helper thread, where Android's app handle is not reachable, so the bundled track was never found and the built-in generated score played instead (and the credit line never showed). The path is now found on the UI thread before the audio thread starts.
- README credit text updated: the track is published by its channel as "copyright free"; the owner states it may be used publicly. Claude did not independently verify the licence terms ("Unverified" in the audit report). The credit stays in README and in the intro.

## Update 2026-12-19 (i): intro track is now "NO BATIDAO" by ZXKAI (MG Plays), private builds only

- The bundled intro track is **NO BATIDÃO - ZXKAI** from the channel No Copyright Music - MG Plays, replacing the earlier song. The MP3 is stored **unmodified** (audio stream copied with `-c copy`, cover art and tags removed only).
- The intro is now **41 seconds**, the length of the track, and starts together with the music. The lightning strike lands at about 17.8 s, where the track's loud section begins. Fade-in 1.5 s at the start; the track's own ending fades out.
- A credit line ("MUSIC NO BATIDAO - ZXKAI VIA MG PLAYS") appears near the end of the intro, only while the bundled track plays. README credits updated; no ownership is claimed.
- **Permission not verified:** the page could not be read, so the licence terms are unknown. The track must not go into any public APK or public repository until the creator's permission to embed and redistribute is confirmed. The public tree keeps an empty placeholder.
- The built-in fallback score is rescaled to the 41-second intro.

## Update 2026-12-19 (h): song removed from the public build

- The public repository and the public APK no longer contain the song: `crates/horizon-client/src/android/intro-song.mp3` is an **empty placeholder**. With the placeholder the intro uses the built-in code-generated score. The history of this branch was rewritten so no commit carries the song.
- A private team build replaces that file with the real song before compiling (it plays from 0:07, fades in and out, 60 s). That private build must be made in a private repository and not be published.
- The "Custom intro song" picker (song stays on the phone) is unchanged.

## Update 2026-12-19 (g): menu buttons, direct launch, song start, low-RAM defaults

- **Main menu grid:** two new buttons under Settings, **Import ZIP** and **Intro Song**, in the same grid as Worlds/Mods/Settings (the grid now has 12 buttons and 6 rows; row height can shrink to fit small screens, checked by the layout test at every size).
- **Direct launch:** pressing Play no longer shows the intro or plays the song; the game starts as soon as the engine is ready, with a still title frame and a progress bar. The intro still plays when the launcher opens and when you come back from the game.
- **Song:** it starts together with the intro. The bundled song now starts at 0:07, where its main (loud) part begins, instead of the quiet first seconds; a song picked by the player starts from its beginning. Fade-in 1.5 s, fade-out over the last 4 s, stops at 60 s.
- **Low-end phones:** on the first start after this update, a phone with 4.5 GB RAM or less is switched once to the **Low-RAM** boost preset and low-detail textures. Everything stays changeable in the settings. No other engine changes: Claude has no way to measure FPS on a phone, so no further speed-up is claimed.
- Limits: built by GitHub Actions only, not run on a phone. Which part of the song contains the vocals was chosen from loudness only (Claude cannot listen to it).

## Update 2026-12-19 (f): 60-second intro with the bundled song, more menu shortcuts

- The intro is now **60 seconds** (the same six-act film, played at double speed) with cinematic black bars at the top and bottom and a music credit line near the end. Still no skip. It plays on launcher open, after Play and on return.
- The intro song is now **Vem Vem by Jmilton**, bundled in the app (`crates/horizon-client/src/android/intro-song.mp3`, cover art and tags stripped) on the owner's statement that the artist gave permission. It fades in over 1.5 s and out over the last 4 s. Credit is in the README and in the intro. A song picked with **Custom intro song** still wins over the bundled one; **Use built-in intro sound** returns to the bundled song. The code-generated score is only a fallback if playback fails (played at double speed).
- Launcher home (Overview) now has two more shortcut cards: **Import ZIP** (map .zip import) and **Custom intro song**. They show when the screen is tall enough for a second row; both also remain in the settings page.
- Not done yet: "MCP Control / Java Control" layout switch in Controls. It needs a decision on what each mode changes.
- Limits: built by GitHub Actions only, not run on a phone; the permission claim for the song is the owner's, not verified by Claude.

## Update 2026-12-19 (e): your own intro song

- New setting **Custom intro song** (FPS/graphics settings page): pick any audio file (MP3, M4A, OGG, WAV, up to 40 MB) from the phone with Android's file picker. The intro then plays that song instead of the built-in score; **Use built-in intro sound** puts the built-in score back. The **Intro sound** switch still turns all intro sound off.
- The song is copied only into the launcher's private folder on the phone (`intro-song.audio`). It is not part of the APK and not in the repository, so no copyrighted music is distributed. Playback uses Android's MediaPlayer and stops when the app goes to the background or the song ends (a song shorter than 2 minutes is followed by silence).
- Limits: built by GitHub Actions only, not run on a phone by Claude; the file picker and MediaPlayer path is untested on a device.

## Update 2026-12-19 (d): 2-minute intro, "Minecraft Block Edition" menu text

### Main menu text
- The line under the Minecraft logo now reads **Minecraft Block Edition** (was a tiny "RUST EDITION"). It is set in the game's own font, about as wide as the logo lettering, and centred under it. The bottom-left version text and the launcher texts use the same name.
- Title geometry test updated for the text line.

### Two-minute intro, no skip
- The intro is now a 120-second, six-act scene: starry aurora night, the BLOCK cube built from 196 flying pixels, charging rings and the strike at 52 s (flash, shockwave, shake), dawn with a rising landscape and the title letters, the feature lines, and a closing flash with a fade-out.
- It plays everywhere, as chosen by the owner: when the launcher opens, after Play before the game starts, and when returning from the game. There is no skip button and taps are ignored while it plays.
- Drawing cost is capped (worst frame ~9,300 vertices, tested against a 30,000 limit) so weak phones stay smooth.

### Intro sound
- New 120-second score generated by code (no recording, nothing to license): pad chords, bells, riser, boom and zap at the strike, title bells, dawn melody, beat and a finale chord. It is streamed through Android AudioTrack, so no big buffer is held in memory, and it stops when the app goes to the background.

### Kept unchanged
Voice chat stays removed, mods default-off, low-detail textures, OpenGL ES auto-selection, package id, signing key.

### Limits
Built by GitHub Actions only; not run on a phone by Claude, so how the intro looks and sounds is untested on a device. Android Home/Back can still leave the app during the intro.

## Update 2026-12-18 (c): voice chat removed for good, mods off by default

### Voice chat removed permanently
- All voice chat code is gone from the launcher and the game: the voice engine, echo canceller, voice settings and groups, voice icons and badge, the in-game voice hooks, the microphone permission request and the microphone declaration in the Android manifest.
- The server plugin (`voice-plugin/`, VoltVoice / Block Voice), its GitHub workflow and `docs/voice-protocol.md` were deleted from the repository. Server owners should delete `VoltVoice-*.jar` from their `plugins` folder (it was the cause of the server crashes reported by the owner).
- The twelve Rust crates that existed only for voice (and `nnnoiseless`, `chacha20poly1305` in the render crate) were removed from the dependency list; `Cargo.lock` is 114 lines smaller. `horizon-friends` keeps its own `chacha20poly1305` use.
- Voice chat is not a mod and cannot be added from the Mods page.

### Every mod is off by default
- On the first start of a profile after this update, every woven and compiled-in mod is turned off once. Mods are then installed and turned on from **Home > Mods** in the launcher. A mod the player had explicitly turned on stays on; settings and keys are kept.
- Covered by a test (`default_off_turns_woven_mods_off_once_and_keeps_explicit_choices`). The Volt mod catalog was already off by default.

### Low-detail textures (new setting, FPS)
- New switch **Low-detail textures** in the launcher's FPS/graphics settings. When on: animated textures (water, lava, fire...) stay on their first frame, so nothing is re-uploaded to the GPU every tick, and a resource pack with big textures is sampled down to vanilla's 16 px.
- It is on by default on Tecno, Infinix and itel phones (first start) and after an automatic switch to OpenGL ES. Changes apply the next time you press Play.
- No Mojang texture pack ("Bare Bones" is Mojang's) and no Minecraft asset is shipped. Honest expectation: vanilla textures are already 16 px, so the gain is moderate on vanilla and larger with HD packs. The bigger FPS levers remain client resolution, render distance and the Boost presets.

### Intro sound (new)
- The BLOCK intro now has its own sound: a rising whoosh, a deep boom when the cube lands, a bright zap for the bolt, soft ticks as the title builds, a light sweep and a warm closing chord. It is generated by code (no recording, no third-party music, nothing to license) and plays through Android's AudioTrack on a helper thread, so the first frame is not delayed.
- Plays when the launcher opens, when Play is pressed (same intro) and in a faster version when returning from the game. New switch **Intro sound** (on by default) in the same settings page.

### Kept unchanged
Maps page, intro animation, OpenGL ES auto-selection for Tecno/Infinix/itel phones, joystick and FPS settings, app name Block Launcher, package id and signing key.

### Limits
Built by GitHub Actions only; not run on a phone by Claude. The intro sound was written and level-checked by tests but could not be listened to or tried on a phone by Claude.

---

## Update 2026-12-18 (b): BLOCK intro animation

### New: cinematic BLOCK intro (own artwork)
- **When the launcher opens:** a 2.8 s intro plays and then fades into the launcher by itself. No tap is needed.
- **When Play is pressed:** the same intro plays as the launch screen (with the progress bar that follows the engine) before the game starts. The minimum launch time is now 2.8 s (was 1.6 s) so the whole sequence reads.
- **When coming back from the game:** a faster 1.5 s version of the same sequence plays, then the launcher appears.
- **The sequence:** pixel particles gather, the BLOCK cube pops in with a flash and a ring of light, the title "BLOCK LAUNCHER" builds letter by letter, a light sweeps across it, an underline grows and "RUST EDITION" fades up.
- **No flicker or black frame:** the very first drawn frame of the intro is already opaque, the clock starts at the first drawn frame (slow start-up cannot eat the animation), and the end is a fade. It is drawn with plain rectangles and text: no video, no texture, no download, no extra load time.
- Taps are ignored while the intro plays; first-run notices wait until it is over.
- Tests: the intro draws at every screen size and at every moment, the first frame is opaque, it finishes by itself at the right time, and the layout fits on all tested screens (`cargo test -p horizon-client --lib volt_world`).

### Why this is not the Mojang Studios intro of the "Reimagined Intro" mod
The mod's code is MIT licensed (Copyright 2026 NoobTrieu), but its animation is taken from the Minecraft Dungeons Mojang animation and the official Minecraft YouTube outro, as its own README says. That material belongs to Mojang/Microsoft and the mod author cannot give permission to redistribute it. So no video, logo or asset of the mod or of Mojang is used, and no look-alike copy was made. The BLOCK intro is original artwork (the BLOCK cube and lightning bolt of the app icon).

### Limits
- Built by GitHub Actions only; not run on a phone by Claude.
- There is no setting yet to switch the intro off.

---

## Update 2026-12-18 (a)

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
