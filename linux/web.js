// A WebKit view that can load Skyzic's own stage/ and core/ files, and nothing else.

import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import WebKit from 'gi://WebKit?version=6.0';

const TYPES = {
    html: 'text/html', js: 'text/javascript', woff2: 'font/woff2', ttf: 'font/ttf', css: 'text/css', png: 'image/png', jpg: 'image/jpeg', webp: 'image/webp',
};

export const root = Gio.File.new_for_uri(import.meta.url).get_parent().get_parent();

export function createView() {
    const allowed = ['stage', 'core'].map(name => root.get_child(name));
    const context = new WebKit.WebContext();
    context.get_security_manager().register_uri_scheme_as_secure('skyzic');
    context.get_security_manager().register_uri_scheme_as_cors_enabled('skyzic');
    context.register_uri_scheme('skyzic', request => {
        const file = root.resolve_relative_path(request.get_path().replace(/^\/+/, ''));
        try {
            if (!allowed.some(folder => file.has_prefix(folder)))
                throw new Error('Not part of Stage');
            const [, bytes] = file.load_contents(null);
            const type = TYPES[file.get_basename().split('.').pop()] ?? 'application/octet-stream';
            request.finish(Gio.MemoryInputStream.new_from_bytes(new GLib.Bytes(bytes)), bytes.length, type);
        } catch (e) {
            request.finish_error(new GLib.Error(Gio.IOErrorEnum, Gio.IOErrorEnum.NOT_FOUND, `${request.get_uri()}: ${e.message}`));
        }
    });

    const manager = new WebKit.UserContentManager();
    manager.register_script_message_handler('skyzic', null);
    const view = new WebKit.WebView({
        web_context: context,
        network_session: WebKit.NetworkSession.new_ephemeral(),
        user_content_manager: manager,
    });
    const settings = view.get_settings();
    settings.enable_webgl = true;
    settings.hardware_acceleration_policy = WebKit.HardwareAccelerationPolicy.ALWAYS;
    settings.enable_write_console_messages_to_stdout = true;
    // By default the page is held near 60 frames a second, even on faster monitors.
    const features = WebKit.Settings.get_all_features();
    for (let i = 0; i < features.get_length(); i++) {
        if (features.get(i).get_identifier() === 'PreferPageRenderingUpdatesNear60FPS')
            settings.set_feature_enabled(features.get(i), false);
    }
    return { view, manager };
}
