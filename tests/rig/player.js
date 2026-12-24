// A pretend music player: shows up on MPRIS like Spotify or a browser would.
// Usage: gjs -m player.js BUSNAME 'JSON {title, artist, album, duration, art}'
// Commands on standard input: play | pause | seek SECONDS | song JSON | quit

import Gio from 'gi://Gio';
import GioUnix from 'gi://GioUnix';
import GLib from 'gi://GLib';

const XML = `<node><interface name="org.mpris.MediaPlayer2.Player">
<property name="PlaybackStatus" type="s" access="read"/><property name="Metadata" type="a{sv}" access="read"/>
<property name="Position" type="x" access="read"/><property name="CanSeek" type="b" access="read"/>
<signal name="Seeked"><arg type="x"/></signal></interface></node>`;

const loop = new GLib.MainLoop(null, false);
let song = JSON.parse(ARGV[1]), status = 'Playing', base = 0, since = GLib.get_monotonic_time();
const position = () => base + (status === 'Playing' ? GLib.get_monotonic_time() - since : 0);
const place = us => {
    base = us;
    since = GLib.get_monotonic_time();
};
const metadata = () => ({
    'mpris:trackid': new GLib.Variant('o', '/track/1'), 'mpris:length': new GLib.Variant('x', Math.round(song.duration * 1e6)),
    'xesam:title': new GLib.Variant('s', song.title), 'xesam:artist': new GLib.Variant('as', [song.artist]),
    'xesam:album': new GLib.Variant('s', song.album ?? ''), 'mpris:artUrl': new GLib.Variant('s', song.art ?? ''),
});
const service = {
    get PlaybackStatus() { return status; }, get Metadata() { return metadata(); },
    get Position() { return Math.round(position()); }, get CanSeek() { return true; },
};
const object = Gio.DBusExportedObject.wrapJSObject(XML, service);
object.export(Gio.DBus.session, '/org/mpris/MediaPlayer2');
Gio.bus_own_name(Gio.BusType.SESSION, `org.mpris.MediaPlayer2.${ARGV[0]}`, Gio.BusNameOwnerFlags.NONE, null, null, null);

const changed = (name, value) => object.emit_property_changed(name, value);
const input = new Gio.DataInputStream({ base_stream: new GioUnix.InputStream({ fd: 0, close_fd: false }) });
const read = () => input.read_line_async(0, null, (s, res) => {
    const [line] = s.read_line_finish_utf8(res);
    if (line === null || line === 'quit')
        return loop.quit();
    const [word, ...rest] = line.split(' ');
    if (word === 'pause' || word === 'play') {
        place(position());
        status = word === 'play' ? 'Playing' : 'Paused';
        changed('PlaybackStatus', new GLib.Variant('s', status));
    } else if (word === 'seek') {
        place(Number(rest[0]) * 1e6);
        object.emit_signal('Seeked', new GLib.Variant('(x)', [Math.round(position())]));
    } else if (word === 'song') {
        song = JSON.parse(rest.join(' '));
        place(0);
        changed('Metadata', new GLib.Variant('a{sv}', metadata()));
    }
    read();
});
read();
loop.run();
