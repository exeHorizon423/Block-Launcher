package dev.chromahunt;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.TextColor;
import org.bukkit.Material;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.logging.Logger;

/** The blocks a round can ask for, and how each one is shown on screen. */
final class BlockPool {
    private final List<Material> materials = new ArrayList<>();

    BlockPool(List<String> names, Logger log) {
        for (String name : names) {
            Material m = Material.matchMaterial(name == null ? "" : name.trim());
            if (m != null && m.isBlock() && !m.isAir() && !m.isLegacy()) {
                materials.add(m);
            } else {
                log.warning("Ignoring unknown block in config: " + name);
            }
        }
    }

    boolean isEmpty() {
        return materials.isEmpty();
    }

    List<Material> all() {
        return materials;
    }

    /** The block's name in the player's own language, in a colour that suits it. */
    static Component label(Material m) {
        return Component.translatable(m.translationKey()).color(colorOf(m));
    }

    static TextColor colorOf(Material m) {
        String n = m.name().toUpperCase(Locale.ROOT);
        if (has(n, "COAL", "BLACK", "OBSIDIAN", "BLACKSTONE")) return TextColor.color(0x555555);
        if (has(n, "REDSTONE", "RED", "NETHERRACK", "CRIMSON")) return TextColor.color(0xFF5555);
        if (has(n, "EMERALD", "GRASS", "GREEN", "LIME", "MOSS", "LEAVES")) return TextColor.color(0x55FF55);
        if (has(n, "LAPIS", "BLUE", "WARPED")) return TextColor.color(0x5577FF);
        if (has(n, "DIAMOND", "CYAN", "PRISMARINE", "ICE")) return TextColor.color(0x55FFFF);
        if (has(n, "GOLD", "SAND", "YELLOW", "GLOWSTONE")) return TextColor.color(0xFFDD33);
        if (has(n, "COPPER", "ORANGE")) return TextColor.color(0xFF9933);
        if (has(n, "IRON", "SNOW", "WHITE", "QUARTZ")) return TextColor.color(0xFFFFFF);
        if (has(n, "PURPLE", "AMETHYST", "MAGENTA")) return TextColor.color(0xAA55FF);
        if (has(n, "PINK")) return TextColor.color(0xFF88CC);
        if (has(n, "DIRT", "LOG", "WOOD", "BROWN", "CLAY", "PODZOL", "MUD")) return TextColor.color(0xC08040);
        return TextColor.color(0xBBBBBB);
    }

    private static boolean has(String n, String... parts) {
        for (String p : parts) {
            if (n.contains(p)) return true;
        }
        return false;
    }
}
