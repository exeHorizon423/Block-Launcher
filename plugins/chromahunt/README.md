# ChromaHunt

A Paper server plugin. A one-minute hunt: find the block, or lose your chunk.

## How a round works
1. When a player joins (or an admin runs `/chromahunt start`), a **spinner** cycles through block names in colour on every player's screen and stops on one block.
2. A **timer bar** at the top of the screen counts down (60 seconds by default).
3. At zero, for every chunk that holds a player, **every block except the chosen one vanishes**, from the sky down to the void.
   - Standing on the chosen block: it stays, so you stay.
   - Not found: the chunk you stand in vanishes and you fall.
4. A short pause, then the next round starts by itself (switchable).

Works in multiplayer. Everything is in `config.yml`: round length, spinner length, pause, which worlds play, which blocks can be chosen.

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
