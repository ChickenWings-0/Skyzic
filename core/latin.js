// Writes Hindi (Devanagari) and Punjabi (Gurmukhi) in English letters, the way people type them.
// Not a translation: the same words, spelled so they can be read and sung along to.
//
// A word is first looked up among everyday spellings, then among English words written in
// Indian letters, and otherwise spelled out by rule. Everything else, Urdu included, is left alone.

import { HINDI, PUNJABI, ENGLISH, BEFORE_ENGLISH } from './latin-words.js';

const INDIC = /[\u0900-\u097f\u0a00-\u0a7f][\u0900-\u097f\u0a00-\u0a7f\u200c\u200d]*/gu;
const GURMUKHI = /[\u0a00-\u0a7f]/u;
export const needsLatin = text => /[\u0904-\u0939\u0958-\u0961\u0a05-\u0a39\u0a59-\u0a5e\u0a74\u0950]/u.test(text ?? '');

const NUKTA = '\u093c', HALANT = '\u094d', ADDAK = '\u0a71';

// The two scripts are laid out alike in Unicode, 256 places apart, so one table serves both.
function toDevanagari(word) {
    return [...word].map(ch => {
        const c = ch.codePointAt(0);
        if (ch === ADDAK || c < 0xa00 || c > 0xa7f)
            return ch;
        if (c === 0xa70)
            return '\u0902';
        return c === 0xa72 || c === 0xa73 ? '' : String.fromCodePoint(c - 0x100);
    }).join('').normalize('NFC');
}

// One spelling for things that are written several ways.
const tidy = word => word.normalize('NFC').replace(/[\u200c\u200d\u093d]/gu, '')
    .replace(/\u0901/gu, '\u0902')
    .replace(/[\u0919\u091e\u0923\u0928]\u094d(?=[\u0915-\u0918\u091a-\u091d\u091f-\u0922\u0924-\u0927\u0936-\u0938])/gu, '\u0902')
    .replace(/\u092e\u094d(?=[\u092a-\u092d])/gu, '\u0902');
// Dots and doubling marks are often left out when typing. The dots in ड़ and ढ़ matter, though.
const loose = word => tidy(word).replace(new RegExp(ADDAK, 'gu'), '').replace(/(?<![\u0921\u0922])\u093c/gu, '');
const bare = word => loose(word).replace(/\u094d/gu, '');
// Punjabi has no letters for the vowels in "call" and "friend", so it borrows the nearest ones.
const open = word => bare(word).replace(/\u0911/gu, '\u0906').replace(/\u0949/gu, '\u093e').replace(/\u0948/gu, '\u0947').replace(/\u0910/gu, '\u090f').replace(/\u0908/gu, '\u0907');

function book(entries, convert = w => w) {
    const exact = new Map(), near = new Map();
    for (const [word, spelling] of entries) {
        const w = convert(word);
        exact.set(tidy(w), spelling);
        if (!near.has(loose(w)))
            near.set(loose(w), spelling);
    }
    return word => exact.get(tidy(word)) ?? near.get(loose(word));
}
const hindi = book(HINDI), punjabi = book(PUNJABI, toDevanagari);
const english = new Map(ENGLISH.map(([w, s]) => [bare(w), s])), englishOpen = new Map(ENGLISH.map(([w, s]) => [open(w), s]));

const CONSONANTS = {
    'क': 'k', 'ख': 'kh', 'ग': 'g', 'घ': 'gh', 'ङ': 'n', 'च': 'ch', 'छ': 'chh', 'ज': 'j', 'झ': 'jh', 'ञ': 'n',
    'ट': 't', 'ठ': 'th', 'ड': 'd', 'ढ': 'dh', 'ण': 'n', 'त': 't', 'थ': 'th', 'द': 'd', 'ध': 'dh', 'न': 'n',
    'प': 'p', 'फ': 'ph', 'ब': 'b', 'भ': 'bh', 'म': 'm', 'य': 'y', 'र': 'r', 'ल': 'l', 'व': 'v', 'ळ': 'l',
    'श': 'sh', 'ष': 'sh', 'स': 's', 'ह': 'h',
};
const DOTTED = { 'क': 'q', 'ख': 'kh', 'ग': 'gh', 'ज': 'z', 'फ': 'f', 'ड': 'd', 'ढ': 'dh', 'स': 'sh', 'य': 'y' };
const VOWELS = {
    'अ': 'a', 'आ': 'aa', 'इ': 'i', 'ई': 'ii', 'उ': 'u', 'ऊ': 'uu', 'ऋ': 'ri', 'ए': 'e', 'ऐ': 'ai', 'ओ': 'o', 'औ': 'au', 'ऑ': 'o', 'ऍ': 'e',
    'ा': 'aa', 'ि': 'i', 'ी': 'ii', 'ु': 'u', 'ू': 'uu', 'ृ': 'ri', 'े': 'e', 'ै': 'ai', 'ो': 'o', 'ौ': 'au', 'ॉ': 'o', 'ॅ': 'e',
};
const LONG = new Set(['aa', 'ii', 'uu', 'e', 'ai', 'o', 'au']);
const LIPS = new Set(['p', 'ph', 'b', 'bh', 'm', 'f']);

// Letters to sounds. Every consonant carries a short "a" unless something says otherwise.
function sounds(word, punjabi) {
    const out = [], chars = [...word.replace(/[\u200c\u200d\u093d]/gu, '').normalize('NFD')];
    let double = false;
    for (let i = 0; i < chars.length; i++) {
        const ch = chars[i];
        if (CONSONANTS[ch]) {
            // ੜ੍ਹ is one sound, "dh", though it's written as two letters.
            if (punjabi && ch === 'ह' && chars[i - 1] === HALANT && out.at(-1)?.s) {
                out.at(-1).s += 'h';
                if (!/[\u093e-\u094d]/u.test(chars[i + 1] ?? ''))
                    out.push({ v: 'a', silent: true, nasal: '' });
                continue;
            }
            const dotted = chars[i + 1] === NUKTA;
            if (dotted)
                i++;
            out.push({ s: (dotted && DOTTED[ch]) || CONSONANTS[ch], double });
            double = false;
            if (chars[i + 1] === HALANT)
                i++;
            else if (!/[\u093e-\u094c]/u.test(chars[i + 1] ?? ''))
                out.push({ v: 'a', silent: true, nasal: '' });
        } else if (VOWELS[ch]) {
            out.push({ v: VOWELS[ch], alone: /[\u0904-\u0914]/u.test(ch), nasal: '' });
        } else if ((ch === '\u0902' || ch === '\u0901') && out.at(-1)?.v) {
            out.at(-1).nasal = ch === '\u0901' ? 'nose' : 'dot';
        } else if (ch === ADDAK) {
            double = true;
        } else if (ch === '\u0903' && i === chars.length - 1) {
            out.push({ s: 'h' });
        }
    }
    return out;
}

// Most of those short "a"s aren't said: सड़क is sadak, not sadaka, and सपना is sapna.
function hush(list, punjabi) {
    const vowels = list.filter(x => x.v), last = list.at(-1);
    if (last?.silent && !last.nasal && vowels.length > 1) {
        const [a, b] = [list.at(-3), list.at(-2)];
        // मित्र and सत्य keep theirs, because they can't be said without it.
        if (!(a?.s && (b.s === 'y' || (b.s === 'r' && /^(t|d|k|g)h?$/.test(a.s)))))
            list.pop();
    }
    for (let i = list.length - 3; i > 1; i--) {
        const x = list[i], before = list[i - 2], next = list[i + 1];
        if (!x.silent || x.nasal || !list[i - 1].s || !before?.v || !next.s || !list[i + 2]?.v)
            continue;
        // It's still heard before an h (अनकही, ankahi) and after a y (शिकायतें, shikayatein).
        if (next.s === 'h' || list[i - 1].s === 'y')
            continue;
        // After a short nasal there's already a cluster: ज़िंदगी stays zindagi. हंसना and ਮੰਗਦਾ don't need it.
        const blocked = before.nasal === 'dot' && !LONG.has(before.v) && !/^(s|sh|h)$/.test(list[i - 1].s) && !(punjabi && /^[dnl]$/.test(next.s));
        if (blocked)
            continue;
        list.splice(i, 1);
        list[i - 1].double = false;
    }
    return list;
}

function spell(list, punjabi) {
    const vowels = list.filter(x => x.v);
    let out = '';
    for (let i = 0; i < list.length; i++) {
        const x = list[i], prev = list[i - 1], next = list[i + 1], after = list[i + 2];
        if (x.s) {
            let s = x.s;
            if (s === 'v' && next?.v && ((prev?.s && !/^ii?$/.test(next.v)) || (next.v === 'aa' && !(punjabi && !prev))))
                s = 'w';
            if (s === 'ph' && !next && prev)
                s = 'f';
            if (s === 'j' && next?.s === 'n' && after?.v && /ज्ञ/u.test(list.word)) {
                out += 'gy';
                i++;
                continue;
            }
            if (s === 'ch' && next?.s === 'chh')
                continue;
            // ਘੁੰਮਦੀ is ghumdi, though ਸੁੰਨਾ is sunna
            if (prev?.nasal && next?.s && ((s === 'm' && out.endsWith('m')) || (s === 'n' && out.endsWith('n'))))
                continue;
            if (s === 'ch' && next?.s === 'ch')
                s = 'c';
            out += x.double && s.length === 1 ? s + s : s;
            continue;
        }

        const first = x === vowels[0], end = !next, closed = x === vowels.at(-1) && !end;
        let v = x.v;
        if (next?.s === 'h' && !next.double) {
            if (v === 'a' && (after?.s || (first && (!after || (after.silent && list[i + 3])))))
                v = 'e';                          // कहना kehna, शहर shehar
            else if (punjabi && v === 'a' && after?.v === 'i') {
                out += 'eh';                      // ਕਹਿੰਦਾ kehnda
                out += after.nasal ? 'n' : '';
                i += 2;
                continue;
            } else if (punjabi && v === 'i')
                v = 'e';                          // ਕਿਹਾ keha
            else if (punjabi && v === 'u' && !prev)
                v = 'o';                          // ਉਹਦਾ ohda
        }
        if (v === 'aa')
            v = end && !x.nasal ? (x.alone && !prev ? 'aa' : 'a')
                : end ? (first || (punjabi && !prev?.v) ? 'aa' : 'a')
                    : first || (closed && !next.v) ? 'aa' : 'a';
        else if (v === 'ii')
            v = end || next.v || next.s === 'y' ? 'i' : 'ee';
        else if (v === 'uu')
            v = end || next.v ? 'u' : 'oo';
        else if (v === 'e' && end && x.nasal)
            v = 'ei';

        // Two vowels in a row get the glide people write between them.
        if (prev?.v) {
            if (x.v === 'aa' && (prev.v === 'i' || prev.v === 'ii')) {
                const glideOnly = list[i - 2]?.v;                                   // ਆਇਆ aaya
                if (glideOnly && prev.v === 'i')
                    out = out.slice(0, -1);
                else if (prev.v === 'i' && punjabi && end)
                    out = `${out.slice(0, -1)}e`;                                   // ਕਰਿਆ kareya
                else if (prev.v === 'i' && !end)
                    out = out.slice(0, -1);                                         // ਪਿਆਰ pyaar
                v = `y${end || prev.v === 'ii' ? 'a' : 'aa'}`;
            } else if (x.v === 'e' && prev.v !== 'u' && prev.v !== 'uu') {
                v = `y${v}`;                                                        // जाए jaaye
            } else if (x.v === 'ii' && end && (prev.v === 'a' || (prev.v === 'aa' && prev === vowels[0]))) {
                v = 'yi';                                                           // गई gayi
            } else if (x.v === 'ii') {
                v = 'i';
            }
        }
        out += v;
        if (x.nasal) {
            const lips = LIPS.has(next?.s);
            out += (lips && !LONG.has(x.v)) || (end && x.v === 'a' && !punjabi) ? 'm' : 'n';
        }
    }
    return out;
}

function byRule(word, punjabi) {
    // बे- means "without", and the word after it keeps its own shape: बेख़बर is bekhabar.
    const stem = !punjabi && word.match(/^बे([क-सळ]़?[क-ह]़?[ा-ौ]?[क-ह].*)$/u);
    if (stem && !/^[क-ह]कर$/u.test(stem[1]))
        return `be${byRule(stem[1], false)}`;
    const list = sounds(word, punjabi);
    list.word = word;
    const hushed = hush(list, punjabi);
    hushed.word = word;
    return spell(hushed, punjabi);
}

function lookUp(word, punjabiScript) {
    const w = punjabiScript ? toDevanagari(word) : word;
    if (word.includes('\u0a74'))
        return 'ik onkar';
    return (punjabiScript ? punjabi(w) : hindi(w)) ?? english.get(bare(w)) ?? (punjabiScript ? englishOpen.get(open(w)) : undefined);
}

const cache = new Map();
function convert(word) {
    if (cache.has(word))
        return cache.get(word);
    const gurmukhi = GURMUKHI.test(word);
    let out = word.replace(/[\u0966-\u096f\u0a66-\u0a6f]/gu, d => String((d.codePointAt(0) & 0xff) - 0x66)).replace(/[\u0964\u0965]/gu, '.');
    if (needsLatin(out)) {
        // Numbers and full stops can sit right against a word.
        out = out.replace(/[^0-9.]+/gu, part => lookUp(part, gurmukhi) ?? byRule(gurmukhi ? toDevanagari(part) : part, gurmukhi));
    }
    if (cache.size > 4000)
        cache.clear();
    cache.set(word, out);
    return out;
}

const englishWords = new Set([...ENGLISH.map(([, s]) => s.toLowerCase()), 'one', 'two']);

// Converts a list of words, which may lean on the ones beside them: आई लव यू is "I love you",
// but आई on its own is "aayi".
export function wordsToLatin(words) {
    const out = words.map(w => needsLatin(w) || /[\u0964-\u096f\u0a66-\u0a6f]/u.test(w) ? w.replace(INDIC, convert) : w);
    for (let i = words.length - 2; i >= 0; i--) {
        const rule = BEFORE_ENGLISH[words[i].match(/[\u0900-\u097f]+/u)?.[0]] ?? BEFORE_ENGLISH[toDevanagari(words[i].match(/[\u0a00-\u0a7f]+/u)?.[0] ?? '')];
        const next = out[i + 1].replace(/[^\p{L}']/gu, '');
        const match = englishWords.has(next.toLowerCase()) && rule?.find(([, before]) => before.test(next));
        if (match)
            out[i] = words[i].replace(INDIC, match[0]);
    }
    return out;
}

export function toLatin(text) {
    const parts = (text ?? '').split(/(\s+)/u), at = parts.map((_, i) => i).filter(i => i % 2 === 0);
    wordsToLatin(at.map(i => parts[i])).forEach((w, n) => {
        parts[at[n]] = w;
    });
    return parts.join('');
}

const capital = s => s.replace(/^(\P{L}*)(\p{L})/u, (_, a, b) => a + b.toUpperCase());

// Lyric lines keep their timing: each word is converted in place.
export function linesToLatin(lines) {
    return (lines ?? []).map(line => {
        if (!needsLatin(line.text) && !line.words?.some(w => needsLatin(w.text)))
            return line;
        const latin = wordsToLatin(line.words.map(w => w.text));
        if (needsLatin(line.words[0]?.text))
            latin[0] = capital(latin[0]);
        // Rebuild the line around its words, keeping the spaces and marks between them.
        let text = '', from = 0;
        line.words.forEach((w, i) => {
            const at = line.text.indexOf(w.text, from);
            if (at < 0) {
                text += `${text ? ' ' : ''}${latin[i]}`;
                return;
            }
            text += toLatin(line.text.slice(from, at)) + latin[i];
            from = at + w.text.length;
        });
        text += toLatin(line.text.slice(from));
        return { ...line, text, words: line.words.map((w, i) => ({ ...w, text: latin[i] })) };
    });
}
