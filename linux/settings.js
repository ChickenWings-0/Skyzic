// Opens Skyzic's settings from the installed folder or from a source checkout.

import Gio from 'gi://Gio';

export function openSettings(root) {
    for (const path of ['schemas', 'extension/schemas']) {
        const folder = root.resolve_relative_path(path);
        if (!folder.get_child('gschemas.compiled').query_exists(null))
            continue;
        const source = Gio.SettingsSchemaSource.new_from_directory(folder.get_path(), Gio.SettingsSchemaSource.get_default(), false);
        const schema = source.lookup('org.gnome.shell.extensions.skyzic', true);
        if (schema)
            return new Gio.Settings({ settings_schema: schema });
    }
    throw new Error("Skyzic's settings are missing. Run ./install.sh again.");
}
