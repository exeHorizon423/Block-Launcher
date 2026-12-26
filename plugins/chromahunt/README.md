# ChromaHunt

A Paper server plugin. A one-minute hunt: find the block, or lose your chunk.

## How a round works
1. When a player joins (or an admin runs `/chromahunt start`), a **colour spinner** cycles through colour names (GREEN, YELLOW, RED, ...) on every player's screen and stops on one colour.
2. A **timer bar** at the top of the screen counts down (60 seconds by default).
3. At zero, for every chunk that holds a player, **every block that is not of the chosen colour vanishes**, from the sky down to the void.
   - Blocks of the chosen colour stay.
   - The blocks each player is standing on also stay, so **nobody falls into the void**. A player who did not find the colour is left on a small floating platform in an empty chunk.
4. A short pause, then the next round starts by itself (switchable).

A block counts as a colour by its name (for example `GREEN_WOOL`, `LIME_CONCRETE`, `EMERALD_ORE`, `GRASS_BLOCK` are all GREEN). Works in multiplayer. Everything is in `config.yml`: round length, spinner length, pause, which worlds play, and the colour list with the words that define each colour.

## Commands
| Command | What it does |
|---|---|
| `/chromahunt start` | Start a round now |
| `/chromahunt stop` | Cancel the round (blocks already gone stay gone) |
| `/chromahunt status` | Show what is running |
| `/chromahunt reload` | Reload `config.yml` |

Permission: `chromahunt.admin` (operators by default). Alias: `/ch`.

## Install
Put `ChromaHunt-1.0.0.jar` in the server's `plugins/` folder and restart. Needs **Paper 26.1 or newer** and **Java 25**.

## Warning
This plugin **destroys terrain on purpose**. Run it on a game world you can lose, list only that world under `worlds:` in `config.yml`, and keep a backup.

## Build
Built by GitHub Actions (`.github/workflows/chromahunt.yml`) with Maven and JDK 25 against Paper API 26.1.2.
