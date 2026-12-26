package dev.chromahunt;

import net.kyori.adventure.bossbar.BossBar;
import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.NamedTextColor;
import net.kyori.adventure.text.format.TextDecoration;
import net.kyori.adventure.title.Title;
import org.bukkit.Chunk;
import org.bukkit.GameMode;
import org.bukkit.Material;
import org.bukkit.Sound;
import org.bukkit.World;
import org.bukkit.block.Block;
import org.bukkit.entity.Player;
import org.bukkit.scheduler.BukkitRunnable;
import org.bukkit.scheduler.BukkitTask;
import org.bukkit.util.BoundingBox;

import java.time.Duration;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Random;
import java.util.Set;
import java.util.UUID;

/**
 * One round: a spinner picks a block, everybody gets a time limit to find it,
 * then every chunk that holds a player loses every block except that one.
 */
final class RoundManager {
    private enum State { IDLE, SPINNING, RUNNING, RESOLVING, PAUSE }

    private final ChromaHuntPlugin plugin;
    private final Random random = new Random();
    private final BossBar bar = BossBar.bossBar(Component.empty(), 1.0f, BossBar.Color.GREEN, BossBar.Overlay.PROGRESS);
    private final Set<UUID> shown = new HashSet<>();

    private ColorPool pool;
    private State state = State.IDLE;
    private ColorPool.HuntColor target;
    private int totalTicks;
    private int remainingTicks;
    private BukkitTask task;
    private boolean startPending;
    private boolean destroying;
    private final List<ClearJob> jobs = new ArrayList<>();

    RoundManager(ChromaHuntPlugin plugin) {
        this.plugin = plugin;
        reload();
    }

    void reload() {
        pool = new ColorPool(plugin.getConfig().getConfigurationSection("colors"), plugin.getLogger());
        if (pool.isEmpty()) {
            plugin.getLogger().warning("No valid colours in config.yml: rounds cannot start.");
        }
    }

    // ------------------------------------------------------------------ events

    void playerJoined(Player player) {
        if (state == State.RUNNING) {
            show(player);
            return;
        }
        if (state == State.IDLE && !startPending && plugin.getConfig().getBoolean("auto-start-on-join", true)) {
            startPending = true;
            // A short wait so the player has loaded in and sees the whole spinner.
            plugin.getServer().getScheduler().runTaskLater(plugin, () -> {
                startPending = false;
                if (state == State.IDLE && participants().size() >= minPlayers()) {
                    beginSpin();
                }
            }, 100L);
        }
    }

    void playerLeft(Player player) {
        hide(player);
    }

    // ---------------------------------------------------------------- commands

    /** Returns an error message, or null when the round started. */
    String startNow() {
        if (pool.isEmpty()) return "No valid colours in config.yml.";
        if (state != State.IDLE && state != State.PAUSE) return "A round is already running.";
        if (participants().isEmpty()) return "No eligible players are online.";
        cancelTask();
        beginSpin();
        return null;
    }

    /** Stops the round. Returns true when blocks had already begun to vanish. */
    boolean stop() {
        boolean wasDestroying = destroying;
        cancelTask();
        releaseJobs();
        hideAll();
        state = State.IDLE;
        return wasDestroying;
    }

    void shutdown() {
        cancelTask();
        releaseJobs();
        hideAll();
    }

    String status() {
        return switch (state) {
            case IDLE -> "Idle. Waiting for a round to start.";
            case SPINNING -> "Choosing the colour...";
            case RUNNING -> "Running: find a " + target.name() + " block, " + (remainingTicks / 20) + "s left.";
            case RESOLVING -> "Time is up: chunks are vanishing.";
            case PAUSE -> "Pause before the next round.";
        };
    }

    // ------------------------------------------------------------------ phases

    private void beginSpin() {
        state = State.SPINNING;
        target = pool.all().get(random.nextInt(pool.all().size()));
        bar.name(Component.text("Choosing a colour...", NamedTextColor.WHITE));
        bar.color(BossBar.Color.WHITE);
        bar.progress(1.0f);
        for (Player p : participants()) show(p);

        final int spinTicks = Math.max(20, plugin.getConfig().getInt("spin-seconds", 4) * 20);
        task = new BukkitRunnable() {
            int t = 0;
            int nextAt = 0;
            ColorPool.HuntColor last = null;

            @Override
            public void run() {
                if (t >= spinTicks) {
                    cancel();
                    finishSpin();
                    return;
                }
                if (t >= nextAt) {
                    ColorPool.HuntColor m;
                    do {
                        m = pool.all().get(random.nextInt(pool.all().size()));
                    } while (m == last && pool.all().size() > 1);
                    last = m;
                    Title title = Title.title(
                            m.banner(),
                            Component.text("Find a block of this colour", NamedTextColor.GRAY),
                            Title.Times.times(Duration.ZERO, Duration.ofMillis(400), Duration.ZERO));
                    for (Player p : participants()) {
                        p.showTitle(title);
                        p.playSound(p.getLocation(), Sound.BLOCK_NOTE_BLOCK_HAT, 0.5f, 0.8f + 1.2f * t / spinTicks);
                    }
                    // The spinner slows down as it nears the end.
                    nextAt = t + 2 + (int) (8.0 * t / spinTicks);
                }
                t++;
            }
        }.runTaskTimer(plugin, 0L, 1L);
    }

    private void finishSpin() {
        Title title = Title.title(
                target.banner(),
                Component.text("Find it before time runs out!", NamedTextColor.YELLOW),
                Title.Times.times(Duration.ZERO, Duration.ofSeconds(3), Duration.ofMillis(500)));
        for (Player p : participants()) {
            p.showTitle(title);
            p.playSound(p.getLocation(), Sound.ENTITY_PLAYER_LEVELUP, 0.8f, 1.0f);
        }
        totalTicks = Math.max(20, plugin.getConfig().getInt("round-seconds", 60) * 20);
        remainingTicks = totalTicks;
        state = State.RUNNING;
        task = new BukkitRunnable() {
            @Override
            public void run() {
                remainingTicks -= 5;
                updateBar();
                if (remainingTicks % 20 == 0) {
                    int secs = remainingTicks / 20;
                    for (Player p : participants()) {
                        p.sendActionBar(Component.text("Find a ", NamedTextColor.GRAY)
                                .append(target.plain())
                                .append(Component.text(" block", NamedTextColor.GRAY)));
                        if (secs > 0 && secs <= 5) {
                            p.playSound(p.getLocation(), Sound.BLOCK_NOTE_BLOCK_PLING, 0.8f, 1.0f + (5 - secs) * 0.15f);
                        }
                    }
                }
                if (remainingTicks <= 0) {
                    cancel();
                    resolve();
                }
            }
        }.runTaskTimer(plugin, 5L, 5L);
        updateBar();
    }

    private void updateBar() {
        float progress = Math.max(0f, Math.min(1f, remainingTicks / (float) totalTicks));
        int secs = Math.max(0, (remainingTicks + 19) / 20);
        bar.progress(progress);
        bar.color(progress > 0.5f ? BossBar.Color.GREEN : progress > 0.2f ? BossBar.Color.YELLOW : BossBar.Color.RED);
        bar.name(Component.text("Find ", NamedTextColor.WHITE)
                .append(target.plain())
                .append(Component.text("  -  " + secs / 60 + ":" + String.format("%02d", secs % 60), NamedTextColor.WHITE)));
    }

    private void resolve() {
        state = State.RESOLVING;
        bar.name(Component.text("Time is up!", NamedTextColor.RED));
        bar.progress(0f);
        bar.color(BossBar.Color.RED);

        Map<String, ClearJob> byChunk = new LinkedHashMap<>();
        List<Block> support = new ArrayList<>();
        for (Player p : participants()) {
            List<Block> under = supportBlocks(p);
            support.addAll(under);
            boolean found = false;
            for (Block b : under) {
                if (target.matches(b.getType())) found = true;
            }
            p.showTitle(Title.title(
                    Component.text("TIME IS UP", NamedTextColor.RED, TextDecoration.BOLD),
                    found ? Component.text("You found " + target.name() + ". Your chunk keeps it.", NamedTextColor.GREEN)
                          : Component.text("Not found. Your chunk is vanishing...", NamedTextColor.RED),
                    Title.Times.times(Duration.ZERO, Duration.ofSeconds(2), Duration.ofMillis(500))));
            p.playSound(p.getLocation(), Sound.ENTITY_WITHER_SPAWN, 0.4f, 1.4f);
            Chunk c = p.getLocation().getChunk();
            byChunk.putIfAbsent(chunkKey(c.getWorld(), c.getX(), c.getZ()), new ClearJob(c));
        }
        // The blocks under each player are never removed, so nobody falls into the void.
        for (Block b : support) {
            ClearJob job = byChunk.get(chunkKey(b.getWorld(), b.getX() >> 4, b.getZ() >> 4));
            if (job != null) job.keep(b);
        }
        jobs.addAll(byChunk.values());
        for (ClearJob job : jobs) {
            job.chunk.addPluginChunkTicket(plugin);
        }

        // Two seconds to read the message, then the clearing starts.
        task = new BukkitRunnable() {
            int wait = 40;

            @Override
            public void run() {
                if (wait-- > 0) return;
                destroying = true;
                int layers = Math.max(1, plugin.getConfig().getInt("clear-layers-per-tick", 24));
                jobs.removeIf(job -> job.step(target, layers));
                if (jobs.isEmpty()) {
                    cancel();
                    afterClear();
                }
            }
        }.runTaskTimer(plugin, 1L, 1L);
    }

    private void afterClear() {
        destroying = false;
        hideAll();
        state = State.PAUSE;
        int pause = Math.max(1, plugin.getConfig().getInt("pause-seconds", 20)) * 20;
        task = new BukkitRunnable() {
            @Override
            public void run() {
                state = State.IDLE;
                if (plugin.getConfig().getBoolean("auto-next-round", true)
                        && !pool.isEmpty() && participants().size() >= minPlayers()) {
                    beginSpin();
                }
            }
        }.runTaskLater(plugin, pause);
    }

    // ----------------------------------------------------------------- helpers

    private static String chunkKey(World w, int cx, int cz) {
        return w.getUID() + ":" + cx + ":" + cz;
    }

    /**
     * The solid blocks a player is standing on (or would land on, if mid-jump):
     * one under each corner and the middle of their feet, searched a few blocks down.
     */
    private List<Block> supportBlocks(Player p) {
        World w = p.getWorld();
        BoundingBox box = p.getBoundingBox();
        double[] xs = {box.getMinX(), box.getMaxX(), (box.getMinX() + box.getMaxX()) / 2};
        double[] zs = {box.getMinZ(), box.getMaxZ(), (box.getMinZ() + box.getMaxZ()) / 2};
        List<Block> out = new ArrayList<>();
        for (double x : xs) {
            for (double z : zs) {
                int bx = (int) Math.floor(x);
                int bz = (int) Math.floor(z);
                int top = (int) Math.floor(box.getMinY() - 0.1);
                for (int y = top; y >= Math.max(w.getMinHeight(), top - 6); y--) {
                    Block b = w.getBlockAt(bx, y, bz);
                    if (!b.getType().isAir() && !b.isLiquid() && !b.isPassable()) {
                        if (!out.contains(b)) out.add(b);
                        break;
                    }
                }
            }
        }
        return out;
    }

    private List<Player> participants() {
        List<String> worlds = plugin.getConfig().getStringList("worlds");
        Set<GameMode> modes = new HashSet<>();
        for (String s : plugin.getConfig().getStringList("game-modes")) {
            try {
                modes.add(GameMode.valueOf(s.trim().toUpperCase(Locale.ROOT)));
            } catch (IllegalArgumentException ignored) {
                // an unknown game mode name is skipped
            }
        }
        List<Player> out = new ArrayList<>();
        for (Player p : plugin.getServer().getOnlinePlayers()) {
            if (p.getGameMode() == GameMode.SPECTATOR || !modes.contains(p.getGameMode())) continue;
            if (!worlds.isEmpty() && !worlds.contains(p.getWorld().getName())) continue;
            out.add(p);
        }
        return out;
    }

    private int minPlayers() {
        return Math.max(1, plugin.getConfig().getInt("min-players", 1));
    }

    private void show(Player p) {
        if (shown.add(p.getUniqueId())) p.showBossBar(bar);
    }

    private void hide(Player p) {
        if (shown.remove(p.getUniqueId())) p.hideBossBar(bar);
    }

    private void hideAll() {
        for (Player p : plugin.getServer().getOnlinePlayers()) p.hideBossBar(bar);
        shown.clear();
    }

    private void cancelTask() {
        if (task != null) {
            task.cancel();
            task = null;
        }
    }

    private void releaseJobs() {
        for (ClearJob job : jobs) job.chunk.removePluginChunkTicket(plugin);
        jobs.clear();
        destroying = false;
    }

    /** Clears one chunk from the top down, a few layers per tick. */
    private final class ClearJob {
        final Chunk chunk;
        final Set<Long> kept = new HashSet<>();
        int y;

        ClearJob(Chunk chunk) {
            this.chunk = chunk;
            this.y = chunk.getWorld().getMaxHeight() - 1;
        }

        private long pack(int x, int y, int z) {
            return ((long) y << 8) | ((long) (x & 15) << 4) | (z & 15);
        }

        void keep(Block b) {
            kept.add(pack(b.getX(), b.getY(), b.getZ()));
        }

        /** Returns true when the whole chunk is done. */
        boolean step(ColorPool.HuntColor color, int layers) {
            int min = chunk.getWorld().getMinHeight();
            for (int i = 0; i < layers && y >= min; i++, y--) {
                for (int x = 0; x < 16; x++) {
                    for (int z = 0; z < 16; z++) {
                        Block b = chunk.getBlock(x, y, z);
                        Material m = b.getType();
                        if (m.isAir() || color.matches(m) || kept.contains(pack(x, y, z))) continue;
                        b.setType(Material.AIR, false);
                    }
                }
            }
            if (y < min) {
                chunk.removePluginChunkTicket(plugin);
                return true;
            }
            return false;
        }
    }
}
