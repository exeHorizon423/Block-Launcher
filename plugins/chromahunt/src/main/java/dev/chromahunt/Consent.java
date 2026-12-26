package dev.chromahunt;

import org.bukkit.configuration.file.YamlConfiguration;

import java.io.File;
import java.io.IOException;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.logging.Logger;

/** Remembers which players said yes to the challenge (plugins/ChromaHunt/players.yml). */
final class Consent {
    private final File file;
    private final Logger log;
    private final Set<UUID> accepted = new HashSet<>();

    Consent(File folder, Logger log) {
        this.file = new File(folder, "players.yml");
        this.log = log;
        if (file.isFile()) {
            List<String> ids = YamlConfiguration.loadConfiguration(file).getStringList("accepted");
            for (String id : ids) {
                try {
                    accepted.add(UUID.fromString(id));
                } catch (IllegalArgumentException ignored) {
                    // a damaged entry is skipped
                }
            }
        }
    }

    boolean has(UUID id) {
        return accepted.contains(id);
    }

    void set(UUID id, boolean yes) {
        if (yes ? accepted.add(id) : accepted.remove(id)) {
            save();
        }
    }

    private void save() {
        YamlConfiguration yaml = new YamlConfiguration();
        yaml.set("accepted", accepted.stream().map(UUID::toString).toList());
        try {
            file.getParentFile().mkdirs();
            yaml.save(file);
        } catch (IOException e) {
            log.warning("Could not save players.yml: " + e.getMessage());
        }
    }
}
