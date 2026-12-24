// Some lyrics on LRCLIB come with an English translation under every line, at the same time as the
// words that are sung. Only the sung words belong on screen, so these are found and left out.

const COMMON = new Set(('the you your my me is are and of to in that it this with for when have be will was not from what who so all has '
    + 'can as our we they his her he she if but how there would no a i just do on at by or an been were them us only').split(' '));

/** How much of a text is everyday English: about 0.4 for English songs, near 0 for Hindi in English letters. */
export function englishness(text) {
    const words = (text ?? '').toLowerCase().match(/[\p{L}\p{M}']+/gu) ?? [];
    return words.length ? words.filter(w => COMMON.has(w)).length / words.length : 0;
}

// Lines that start together, in the order they were written.
function together(lines) {
    const groups = [];
    for (const line of lines) {
        if (groups.length && Math.abs(line.start - groups.at(-1)[0].start) < 0.05)
            groups.at(-1).push(line);
        else
            groups.push([line]);
    }
    return groups;
}

/** Takes lines sorted by start, and gives back the ones that are sung. */
export function withoutTranslation(lines) {
    const groups = together(lines.filter(l => l.text)), pairs = groups.filter(g => g.length > 1);
    // Two voices singing at once is normal now and then, but not through most of a song.
    if (pairs.length < 4 || pairs.length < groups.length * 0.4)
        return lines;
    const at = n => englishness(pairs.map(g => g[n]?.text ?? '').join(' '));
    const first = at(0), second = at(1);
    // Both in English? Then it's a duet.
    if (Math.max(first, second) < 0.2 || Math.min(first, second) > 0.12)
        return lines;
    const sung = first < second ? 0 : 1, dropped = new Set();
    for (const group of pairs) {
        const keep = group[sung];
        group.forEach(l => l !== keep && dropped.add(l));
        // The sung line often ends the moment it starts, to make way for the translation.
        keep.end = Math.max(...group.map(l => l.end ?? 0)) || null;
    }
    return lines.filter(l => !dropped.has(l));
}

const text = found => (found.syncedLyrics ?? '').replace(/\[[^\]]*\]|<[^>]*>/g, ' ');

/** Which of these results are a translation, or carry one? Returns the ones to avoid if there's another choice. */
export function translations(results) {
    const timed = results.filter(r => r.syncedLyrics), avoid = new Set();
    for (const r of timed) {
        const stamps = r.syncedLyrics.match(/^\s*\[\d+:[\d.:]+\](?=.*\S)/gm) ?? [];
        if (stamps.length > 8 && new Set(stamps.map(s => s.trim())).size < stamps.length * 0.72)
            avoid.add(r);
    }
    // When most versions of a song aren't in English, the odd one that is has been translated.
    const english = timed.filter(r => englishness(text(r)) >= 0.25);
    if (english.length && english.length < timed.length / 2)
        english.forEach(r => avoid.add(r));
    return avoid;
}
