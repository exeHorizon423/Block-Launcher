package dev.chromahunt;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.NamedTextColor;
import org.bukkit.command.Command;
import org.bukkit.command.CommandSender;
import org.bukkit.entity.Player;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.entity.EntityDamageEvent;
import org.bukkit.event.inventory.InventoryClickEvent;
import org.bukkit.event.inventory.InventoryDragEvent;
import org.bukkit.event.player.PlayerJoinEvent;
import org.bukkit.event.player.PlayerQuitEvent;
import org.bukkit.plugin.java.JavaPlugin;

import java.util.List;
import java.util.Locale;

public final class ChromaHuntPlugin extends JavaPlugin implements Listener {
    private RoundManager rounds;
    private Consent consent;

    @Override
    public void onEnable() {
        saveDefaultConfig();
        consent = new Consent(getDataFolder(), getLogger());
        rounds = new RoundManager(this, consent);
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
    public void onFall(EntityDamageEvent event) {
        if (event.getCause() == EntityDamageEvent.DamageCause.FALL
                && event.getEntity() instanceof Player player && rounds.isFallSafe(player)) {
            event.setCancelled(true);
        }
    }

    @EventHandler
    public void onMenuClick(InventoryClickEvent event) {
        if (!(event.getInventory().getHolder() instanceof ChallengeMenu menu)) return;
        event.setCancelled(true);
        if (!(event.getWhoClicked() instanceof Player player)
                || event.getClickedInventory() != event.getInventory()) return;
        int slot = event.getSlot();
        if (slot == ChallengeMenu.YES_SLOT) {
            if (menu.stage() == ChallengeMenu.Stage.START) {
                // Second pop-up: "Are you sure?" (opened next tick, not inside the click).
                getServer().getScheduler().runTask(this, () -> ChallengeMenu.open(player, ChallengeMenu.Stage.CONFIRM));
            } else {
                consent.set(player.getUniqueId(), true);
                player.closeInventory();
                player.sendMessage(Component.text("You are in the challenge, at your own risk. Good luck!", NamedTextColor.GREEN));
                rounds.playerReady(player);
            }
        } else if (slot == ChallengeMenu.NO_SLOT) {
            player.closeInventory();
            player.sendMessage(Component.text("You stay out of the challenge. Type /chromahunt join to change your mind.",
                    NamedTextColor.YELLOW));
        }
    }

    @EventHandler
    public void onMenuDrag(InventoryDragEvent event) {
        if (event.getInventory().getHolder() instanceof ChallengeMenu) event.setCancelled(true);
    }

    @EventHandler
    public void onQuit(PlayerQuitEvent event) {
        rounds.playerLeft(event.getPlayer());
    }

    @Override
    public boolean onCommand(CommandSender sender, Command command, String label, String[] args) {
        String sub = args.length == 0 ? "status" : args[0].toLowerCase(Locale.ROOT);
        boolean admin = sender.hasPermission("chromahunt.admin");
        switch (sub) {
            case "join" -> {
                if (sender instanceof Player player) {
                    ChallengeMenu.open(player, ChallengeMenu.Stage.START);
                } else {
                    sender.sendMessage("Only players can join.");
                }
            }
            case "leave" -> {
                if (sender instanceof Player player) {
                    consent.set(player.getUniqueId(), false);
                    sender.sendMessage(Component.text("You left the challenge.", NamedTextColor.YELLOW));
                }
            }
            case "status" -> sender.sendMessage(Component.text(rounds.status(), NamedTextColor.AQUA));
            case "start", "stop", "reload" -> {
                if (!admin) {
                    sender.sendMessage(Component.text("You do not have permission.", NamedTextColor.RED));
                    return true;
                }
                switch (sub) {
                    case "start" -> {
                        String error = rounds.startNow();
                        sender.sendMessage(error != null
                                ? Component.text(error, NamedTextColor.RED)
                                : Component.text("Round starting.", NamedTextColor.GREEN));
                    }
                    case "stop" -> {
                        boolean late = rounds.stop();
                        sender.sendMessage(Component.text(late
                                ? "Round stopped. Blocks that had already vanished stay gone."
                                : "Round stopped. Nothing was removed.", NamedTextColor.YELLOW));
                    }
                    default -> {
                        reloadConfig();
                        rounds.reload();
                        sender.sendMessage(Component.text("ChromaHunt config reloaded.", NamedTextColor.GREEN));
                    }
                }
            }
            default -> sender.sendMessage(Component.text(
                    "Usage: /chromahunt <join|leave|status|start|stop|reload>", NamedTextColor.RED));
        }
        return true;
    }

    @Override
    public List<String> onTabComplete(CommandSender sender, Command command, String alias, String[] args) {
        if (args.length == 1) {
            return List.of("join", "leave", "status", "start", "stop", "reload").stream()
                    .filter(s -> s.startsWith(args[0].toLowerCase(Locale.ROOT)))
                    .toList();
        }
        return List.of();
    }
}
