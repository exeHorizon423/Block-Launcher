package dev.chromahunt;

import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.TextColor;
import net.kyori.adventure.text.format.TextDecoration;
import org.bukkit.Material;
import org.bukkit.configuration.ConfigurationSection;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.logging.Logger;

/** The colours a round can ask for, read from config.yml. */
final class ColorPool {
    /** One colour of the hunt. A block belongs to it when its name matches. */
    record HuntColor(String name, TextColor color, List<String> keywords, List<String> exclude) {
        boolean matches(Material m) {
            if (m == null || !m.isBlock() || m.isAir() || m.isLegacy()) return false;
            String n = m.name();
            for (String e : exclude) {
                if (n.contains(e)) return false;
            }
            for (String k : keywords) {
                if (n.contains(k)) return true;
            }
            return false;
        }

        /** The colour name as a big coloured title, framed by colour squares. */
        Component banner() {
            return Component.text("\u2588\u2588 " + name + " \u2588\u2588", color).decorate(TextDecoration.BOLD);
        }

        Component plain() {
            return Component.text(name, color).decorate(TextDecoration.BOLD);
        }
    }

    private final List<HuntColor> colors = new ArrayList<>();

    ColorPool(ConfigurationSection section, Logger log) {
        if (section == null) return;
        for (String key : section.getKeys(false)) {
            ConfigurationSection c = section.getConfigurationSection(key);
            if (c == null) continue;
            List<String> keywords = upper(c.getStringList("keywords"));
            if (keywords.isEmpty()) {
                log.warning("Colour '" + key + "' has no keywords and is ignored.");
                continue;
            }
            TextColor rgb;
            try {
                rgb = TextColor.color(Integer.parseInt(c.getString("rgb", "FFFFFF").replace("#", ""), 16));
            } catch (NumberFormatException e) {
                log.warning("Colour '" + key + "' has a bad rgb value; using white.");
                rgb = TextColor.color(0xFFFFFF);
            }
            colors.add(new HuntColor(c.getString("name", key).toUpperCase(Locale.ROOT), rgb,
                    keywords, upper(c.getStringList("exclude"))));
        }
    }

    boolean isEmpty() {
        return colors.isEmpty();
    }

    List<HuntColor> all() {
        return colors;
    }

    private static List<String> upper(List<String> in) {
        List<String> out = new ArrayList<>();
        for (String s : in) {
            if (s != null && !s.isBlank()) out.add(s.trim().toUpperCase(Locale.ROOT));
        }
        return out;
    }
}
