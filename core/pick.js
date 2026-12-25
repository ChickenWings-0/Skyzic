// The looks Stage has, and which one suits a song.

import { findChoruses } from './compose.js';
import { toLatin } from './latin.js';
import { fold } from './names.js';

// In the order of the number keys. "suits" is shown next to the name.
export const STYLES = [
    { id: 'afterglow', name: 'Afterglow', suits: 'Most songs' },
    { id: 'chrome', name: 'Chrome', suits: 'Rap, electronic' },
    { id: 'eclipse', name: 'Eclipse', suits: 'Dreamy songs, R&B' },
    { id: 'riot', name: 'Riot', suits: 'Hard rap, punk, metal' },
    { id: 'overdrive', name: 'Overdrive', suits: 'Trap, phonk, synthwave' },
    { id: 'encore', name: 'Encore', suits: 'Dance, big sing-alongs' },
    { id: 'helium', name: 'Helium', suits: 'Pop, party songs' },
    { id: 'darkroom', name: 'Darkroom', suits: 'Slow songs, heartbreak' },
    { id: 'pulse', name: 'Pulse', suits: 'Songs without lyrics' },
];

// Words that give a song's mood away: English, Hindi and Punjabi as people type them, and a little Spanish.
const words = list => list.trim().split(/\s+/).join('|');
const MOODS = [
    // sad
    words(`cry(ing)? cried tears? goodbyes? alone lonel\\w+ hurts? broken heartbr\\w+ sorry pain miss(ed|ing)? lost gone leav(e|es|ing) left
        remember forget memor(y|ies) empty sad sorrow regrets? without die scars? tired dard yaa?d(ein|en|aa?n)? judaa?i? tanh\\w+ bewafa\\w* alvida
        gha?m aa?ns(u|oo) rona roy[aei] adhoor\\w+ khamosh\\w* hanju\\w* vichh?o\\w+ llor\\w+ adios dolor triste olvid\\w+ soledad`),
    // party
    words(`danc(e|es|ing|in|ed) part(y|ies|yin|ying) dj disco groov\\w+ shak(e|in|ing) jump(in|ing)? funk\\w* club floor happy sunshine
        summer(s|time)? sugar honey cand(y|ies) sweet\\w* smil(e|es|ing) fun celebrat\\w+ clap boogie bounce sparkl\\w+ nach\\w* naach\\w* thumk\\w+
        dhol bhangra giddh?a masti jhoo?m\\w* balle shava+ holi bail\\w+ fiesta perre\\w+`),
    // night drives
    words(`driv(e|es|ing|in) cars? rid(e|es|ing|in) roads? streets? highway freeway wheels? engine speed lane headlights? neon city gas whip benz
        lambo\\w* ferrari porsche bmw coupe bentley mustang jeep truck roll(in|ing) miles rac(e|ing) drift turbo nights? midnight
        gadd?i(yan)? gaadi ged(i|iyan) sadak calles? carro`),
    // anger
    words(`fight\\w* kill(s|ed|er|ers|in|ing|a|as)? murder\\w* blood\\w* bleed\\w* hell devils? demons? guns? shoot\\w* war hate[sd]? rage scream\\w*
        smash\\w* destroy\\w* enem(y|ies) monsters? beasts? savage viole\\w+ psycho insane rebel riot chaos bombs? knife blade dead death mad
        khoon dushman jung badla vairi goli(yan)? asla gandas\\w* badmash\\w*`),
    // a crowd singing along
    `${words(`everybody everyone together hands sing(ing|in)? world champions? hero(es)? forever alive stand believ\\w+ tonight higher rise
        brothers? we weve our us wo+a*h+`)}|(na na|la la|ho ho|he+y+ he+y+|o+h+ o+h+)`,
    // space and dreams
    words(`space moon stars? sky skies planets? universe galax\\w+ gravity orbit dream(s|ing|in|er)? float(in|ing)? heavens? angels? infinit\\w+
        eternity ocean drown\\w* dark(ness)? shadows? slow(ly)? chaa?nd taa?r[ae] aa?sm?aa?n khwaa?b falak`),
    // showing off
    words(`money cash bands? racks? gang flex\\w* drip\\w* gucci prada louis rolex rollie diamonds? chains? rich millions? billions? trap\\w*
        hustl\\w+ hood boss swag designer fame haters? rap(per|pers|pin)? paisa paise jatt\\w* yaar(an|on|i)? brand\\w* gabru ayy?`),
    // love
    words(`love\\w* lovin baby babe kiss\\w* hearts? darling touch eyes arms dil pyaa?r jaa?n(u|a|am|iya)? sajn\\w* sanam mahi soni(ye|a|yo)?
        tere teri tera tujhe? tumhar\\w* humsafar ishq mohabb?at muhabb?at amor corazon besos?`),
].map(list => new RegExp(`\\b(${list})\\b`));
// Without these it's a language the lists above don't know, and they say little about the song.
const COMMON = /\b(the|you|and|my|it|hai|hain|main|mein|ki|ke|ka|nu|naal|vich|teri|tere|mera|meri)\b/;

// How much each trait speaks for a look. Fitted on 128 well-known songs of all kinds, then rounded and evened out by hand.
// On songs it wasn't fitted on, 7 of 10 get a look that suits them, and most of the others get Afterglow.
const WEIGHTS = {
    //         always  slow  fast   sad party drive anger crowd space  show  love  chorus  repeats  bright cover  other language
    afterglow: [-1.0, -0.2, -0.2, -0.1, -0.1, -0.1,  0.0, -0.2, -0.1, -0.2, -0.1,   -0.3,    -0.4,   -0.1,              1.5],
    chrome:    [ 0.0, -1.0,  2.1,  0.0, -0.3,  0.0,  0.3,  0.1, -0.3,  1.5, -0.5,   -0.5,     0.0,    0.3,              0.0],
    eclipse:   [-0.1,  1.5, -0.8, -0.6,  0.0, -0.4,  0.0,  0.2,  2.2, -0.4, -0.3,   -0.6,    -0.4,   -1.0,              0.0],
    riot:      [ 0.9, -0.7,  1.2, -0.1, -0.7, -1.0,  1.0, -1.0,  0.5,  0.1, -1.2,    0.2,     0.4,   -0.7,             -1.5],
    overdrive: [ 0.1,  0.2, -0.3,  0.1, -0.4,  2.3, -0.7,  0.5, -0.5,  0.6,  0.7,   -0.3,    -0.4,   -0.6,              0.0],
    encore:    [ 0.3,  0.3, -1.2, -0.3, -1.1, -0.5,  0.8,  1.1,  0.1, -0.2, -0.4,    0.7,    -0.1,    0.2,              0.0],
    helium:    [ 0.0, -1.0, -0.1, -1.0,  2.6,  0.3, -1.0, -0.2, -1.0, -0.8,  0.2,    1.0,     0.7,    1.3,              0.0],
    darkroom:  [-0.4,  1.8, -0.8,  1.8, -0.6, -0.7,  0.0, -0.4, -0.6, -0.6,  1.1,   -0.2,     0.2,    0.0,              0.0],
};
// Looks that can stand in for each other.
const KIND = { eclipse: 'calm', darkroom: 'calm', chrome: 'hard', riot: 'hard', overdrive: 'hard', encore: 'bright', helium: 'bright', afterglow: 'any' };

const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const total = (list, f) => list.reduce((a, x) => a + f(x), 0);

// What the lyrics, the cover, and the sound the last time it played say about a song.
function traits({ lines, title, profile }, palette) {
    const text = lines.map(l => fold(toLatin(l.text))), all = text.join(' ').split(' '), name = fold(toLatin(title));
    let speed = total(lines, l => l.words.length) / (total(lines, l => l.end - l.start) || 1);
    if (profile?.bpm)
        speed += clamp((profile.bpm - 105) / 60, -0.5, 0.6);
    if (profile?.punch)
        speed += clamp((profile.punch - 0.5) * 1.2, -0.4, 0.5);
    return [
        1, clamp(2 - speed, 0, 1), clamp((speed - 2.1) / 1.5, 0, 1),
        ...MOODS.map(m => 1 - Math.exp(-8 * (text.filter(t => m.test(t)).length / lines.length + (m.test(name) ? 0.12 : 0)))),
        total(findChoruses(lines, title), ([a, b]) => b - a + 1) / lines.length,
        1 - new Set(all).size / all.length,
        (palette?.light ?? 0.5) - 0.5,
        text.filter(t => COMMON.test(t)).length < lines.length * 0.2 ? 1 : 0,
    ];
}

// The look that suits a song best. "except" holds looks that can't be used.
export function pickStyle(song, palette = null, except = new Set()) {
    const left = Object.keys(WEIGHTS).filter(id => !except.has(id));
    if (!left.length || !song.lines?.length)
        return except.has('pulse') ? left[0] : 'pulse';
    const t = traits(song, palette);
    const odds = id => Math.exp(total(WEIGHTS[id].map((w, i) => w * t[i]), v => v));
    const best = left.reduce((a, b) => odds(b) > odds(a) ? b : a);
    // Not sure? Afterglow suits anything.
    const sure = total(left.filter(id => KIND[id] === KIND[best]), odds) / total(left, odds);
    return sure < 0.42 && left.includes('afterglow') ? 'afterglow' : best;
}
