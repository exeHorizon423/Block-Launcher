package dev.chromahunt;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.NamedTextColor;
import org.bukkit.command.Command;
import org.bukkit.command.CommandSender;
import org.bukkit.entity.Player;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.player.PlayerJoinEvent;
import org.bukkit.event.player.PlayerQuitEvent;
import org.bukkit.plugin.java.JavaPlugin;

import java.util.List;
import java.util.Locale;

public final class ChromaHuntPlugin extends JavaPlugin implements Listener {
    private RoundManager rounds;

    @Override
    public void onEnable() {
        saveDefaultConfig();
        rounds = new RoundManager(this);
        getServer().getPluginManager().registerEvents(this, this);
        getLogger().info("ChromaHunt enabled.");
    }

    @Override
    public void onDisable() {
        if (rounds != null) {
            rounds.shutdown();
        }
    }

    @EventHandler
    public void onJoin(PlayerJoinEvent event) {
        rounds.playerJoined(event.getPlayer());
    }

    @EventHandler
    public void onQuit(PlayerQuitEvent event) {
        rounds.playerLeft(event.getPlayer());
    }

    @Override
    public boolean onCommand(CommandSender sender, Command command, String label, String[] args) {
        String sub = args.length == 0 ? "status" : args[0].toLowerCase(Locale.ROOT);
        switch (sub) {
            case "start" -> {
                String error = rounds.startNow();
                if (error != null) {
                    sender.sendMessage(Component.text(error, NamedTextColor.RED));
                } else {
                    sender.sendMessage(Component.text("Round starting.", NamedTextColor.GREEN));
                }
            }
            case "stop" -> {
                boolean late = rounds.stop();
                sender.sendMessage(Component.text(late
                        ? "Round stopped. Blocks that had already vanished stay gone."
                        : "Round stopped. Nothing was removed.", NamedTextColor.YELLOW));
            }
            case "reload" -> {
                reloadConfig();
                rounds.reload();
                sender.sendMessage(Component.text("ChromaHunt config reloaded.", NamedTextColor.GREEN));
            }
            case "status" -> sender.sendMessage(Component.text(rounds.status(), NamedTextColor.AQUA));
            default -> sender.sendMessage(Component.text("Usage: /chromahunt <start|stop|status|reload>", NamedTextColor.RED));
        }
        return true;
    }

    @Override
    public List<String> onTabComplete(CommandSender sender, Command command, String alias, String[] args) {
        if (args.length == 1) {
            return List.of("start", "stop", "status", "reload").stream()
                    .filter(s -> s.startsWith(args[0].toLowerCase(Locale.ROOT)))
                    .toList();
        }
        return List.of();
    }
}
