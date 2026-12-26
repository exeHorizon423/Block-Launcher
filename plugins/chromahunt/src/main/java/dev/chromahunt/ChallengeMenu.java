package dev.chromahunt;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.NamedTextColor;
import net.kyori.adventure.text.format.TextDecoration;
import org.bukkit.Bukkit;
import org.bukkit.Material;
import org.bukkit.entity.Player;
import org.bukkit.inventory.Inventory;
import org.bukkit.inventory.InventoryHolder;
import org.bukkit.inventory.ItemStack;
import org.bukkit.inventory.meta.ItemMeta;

import java.util.List;

/**
 * The two pop-ups a player sees once: "Start the Game Challenge" and "Are you sure?".
 * They are chest menus, which every client supports.
 */
final class ChallengeMenu implements InventoryHolder {
    enum Stage { START, CONFIRM }

    static final int YES_SLOT = 11;
    static final int NO_SLOT = 15;

    private final Stage stage;
    private Inventory inventory;

    private ChallengeMenu(Stage stage) {
        this.stage = stage;
    }

    Stage stage() {
        return stage;
    }

    @Override
    public Inventory getInventory() {
        return inventory;
    }

    static void open(Player player, Stage stage) {
        ChallengeMenu menu = new ChallengeMenu(stage);
        boolean first = stage == Stage.START;
        menu.inventory = Bukkit.createInventory(menu, 27,
                Component.text(first ? "Start the Game Challenge" : "Are you sure?", NamedTextColor.DARK_RED,
                        TextDecoration.BOLD));
        if (first) {
            menu.inventory.setItem(YES_SLOT, item(Material.LIME_CONCRETE, "START THE CHALLENGE", NamedTextColor.GREEN,
                    List.of("Find the colour before the timer ends.",
                            "If you do not, your chunk vanishes.")));
            menu.inventory.setItem(NO_SLOT, item(Material.RED_CONCRETE, "NOT NOW", NamedTextColor.RED,
                    List.of("You stay out of the challenge.", "Type /chromahunt join to come back.")));
        } else {
            menu.inventory.setItem(YES_SLOT, item(Material.LIME_CONCRETE, "YES - AT MY OWN RISK", NamedTextColor.GREEN,
                    List.of("Your chunk can disappear completely.",
                            "You play at your own risk.")));
            menu.inventory.setItem(NO_SLOT, item(Material.RED_CONCRETE, "NO", NamedTextColor.RED,
                    List.of("Cancel. Nothing will happen to you.")));
        }
        player.openInventory(menu.inventory);
    }

    private static ItemStack item(Material material, String name, NamedTextColor color, List<String> lore) {
        ItemStack stack = new ItemStack(material);
        ItemMeta meta = stack.getItemMeta();
        meta.displayName(Component.text(name, color, TextDecoration.BOLD).decoration(TextDecoration.ITALIC, false));
        meta.lore(lore.stream()
                .map(line -> (Component) Component.text(line, NamedTextColor.GRAY).decoration(TextDecoration.ITALIC, false))
                .toList());
        stack.setItemMeta(meta);
        return stack;
    }
}
