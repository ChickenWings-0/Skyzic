// Turns messy player titles into something a lyrics database can recognise.

const NOISE = /\b(official|video|audio|lyrics?|lyrical|visuali[sz]er|music video|hd|hq|4k|uhd|1080p|720p|mv|m\/v|remaster(ed)?|explicit|clean version|full song|with lyrics|colou?r coded|teaser|premiere|clip|vevo|out now|prod\.?)\b/iu;
const FEAT = /\s*[([]?\b(?:feat|ft|featuring)\b\.?\s+[^)\]]*[)\]]?/iu;
const DASH = /\s+[-–—|]\s+|\s*[|]\s*/u;

export function fold(text) {
    return (text ?? '')
        .normalize('NFKD').replace(/\p{Mn}/gu, '')
        .toLowerCase()
        .replace(/&/g, ' and ')
        .replace(/['’‘`´]/g, '')
        .replace(/[^\p{L}\p{N}]+/gu, ' ')
        .trim();
}

export function cleanTitle(raw) {
    let t = (raw ?? '').normalize('NFC').replace(/\s+/g, ' ').trim();
    // Drop bracketed notes like "(Official Video)", but keep "(Remix)": that is another song.
    t = t.replace(/\s*[([【「][^)\]】」]*[)\]】」]/gu, m => NOISE.test(m) ? '' : m);
    t = t.replace(FEAT, '');
    // Trailing notes without brackets: "Song - 2011 Remaster", "Song | Official Video"
    const parts = t.split(DASH);
    while (parts.length > 1 && NOISE.test(parts.at(-1)))
        parts.pop();
    t = parts.join(' - ');
    t = t.replace(/\s+(official\s+)?((music|lyric)\s+)?(video|audio)\s*$/iu, '');
    t = t.replace(/\s+#\S+/gu, '').replace(/^["“”]+|["“”]+$/gu, '');
    return t.trim() || (raw ?? '').trim();
}

export function cleanArtist(raw) {
    return (raw ?? '')
        .replace(/\s+-\s+Topic$/iu, '')
        .replace(/VEVO$/u, '')
        .replace(/\s+(official|music|tv|channel)$/iu, '')
        .replace(/([\p{Ll}])([\p{Lu}])/gu, '$1 $2')
        .trim();
}

export function mainArtist(raw) {
    return (raw ?? '').split(/\s*(?:,|;|\/|&|\bx\b|\band\b|\bfeat\b\.?|\bft\b\.?|\bfeaturing\b|\bwith\b)\s*/iu)[0].trim() || (raw ?? '').trim();
}

// The (artist, title) pairs worth trying, best first. Music apps give clean fields.
// Browsers give a video title and a channel name.
export function guesses(song) {
    const title = cleanTitle(song.title);
    const out = [];
    const add = (artist, t) => {
        artist = artist?.trim();
        t = t?.trim();
        if (t && !out.some(g => fold(g.artist) === fold(artist) && fold(g.title) === fold(t)))
            out.push({ artist: artist ?? '', title: t });
    };
    if (!song.browser) {
        add(song.artist, title);
        add(mainArtist(song.artist), title);
        add(mainArtist(song.artist), title.replace(/\s*[([][^)\]]*[)\]]/gu, '').split(DASH)[0]);
        return out;
    }
    const channel = cleanArtist(song.artist);
    if (/ - Topic$/iu.test(song.artist ?? '') || song.album)
        add(channel, title);
    const quoted = title.match(/^(.+?)\s*["“'‘](.+?)["”'’]\s*$/u);
    if (quoted)
        add(quoted[1].replace(/\s*[-–—:]$/u, ''), quoted[2]);
    const parts = title.split(/\s+[-–—|]\s+|\s*[|]\s*|:\s+/u).filter(Boolean);
    if (parts.length > 1) {
        add(parts[0], parts[1]);
        add(mainArtist(parts[0]), parts[1]);
        add(parts[1], parts[0]);
    }
    add(channel, title);
    return out;
}
