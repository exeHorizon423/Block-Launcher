# ChromaHunt

A Paper server plugin. A one-minute hunt: find the block, or lose your chunk.

## How a round works
1. **First time a player joins**, a pop-up appears: "Start the Game Challenge". Then a second one: "Are you sure?" with **Yes - at my own risk**. Players who do not say yes never lose a chunk. (`/chromahunt join` opens it again, `/chromahunt leave` opts out.)
2. When a player who said yes is online, a **colour spinner** cycles through colour names (GREEN, YELLOW, RED, ...) and stops on one colour.
3. A **timer bar** counts down from 60 seconds. Its text slides from green through yellow to red; in the last seconds it turns red and says **CHECK**.
4. When the timer disappears, every chunk that holds a player vanishes down to bedrock (bedrock stays, so nobody falls into the void):
   - **Found it** (standing on a block of the colour, or carrying one in the inventory): everything vanishes except blocks of that colour.
   - **Did not find it**: the whole chunk vanishes.
5. Fall damage is switched off for 30 seconds for the players in the round. Then a short pause and the next round starts by itself (switchable).

A block counts as a colour by its name (`GREEN_WOOL`, `LIME_CONCRETE`, `EMERALD_ORE`, `GRASS_BLOCK` are all GREEN). Works in multiplayer. Everything is in `config.yml`.

## Commands
| Command | Who | What it does |
|---|---|---|
| `/chromahunt join` | everyone | Open the "Start the Game Challenge" pop-up |
| `/chromahunt leave` | everyone | Leave the challenge |
| `/chromahunt status` | everyone | Show what is running |
| `/chromahunt start` | operators | Start a round now |
| `/chromahunt stop` | operators | Cancel the round (blocks already gone stay gone) |
| `/chromahunt reload` | operators | Reload `config.yml` |

Alias: `/ch`.

## Install
Put `ChromaHunt-1.0.0.jar` in the server's `plugins/` folder and restart. Built for **Paper 26.3** (Minecraft 26.3) and needs **Java 25**.

## Warning
This plugin **destroys terrain on purpose**. Run it on a game world you can lose, list only that world under `worlds:` in `config.yml`, and keep a backup.

## Build
Built by GitHub Actions (`.github/workflows/chromahunt.yml`) with Maven and JDK 25 against Paper API 26.3.build.278.
