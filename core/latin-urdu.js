// Urdu leaves out most short vowels, so its letters alone don't say how a word sounds.
// This file turns Urdu into the shapes latin.js already knows: first by finding the same word
// in the Hindi and Punjabi lists, and otherwise by writing it in Hindi letters as well as it can.

const LETTERS = /[\u0620-\u065f\u0670-\u06d3\u06d5\u06ee\u06ef\u0768]/u;
// Only Urdu uses these. Arabic and Persian songs don't have them, and are left alone.
const URDU_ONLY = /[\u0679\u0688\u0691\u06ba\u06c1\u06d2]/gu;

/** Is this text Urdu, or Punjabi in Urdu letters? */
export function isUrdu(text) {
    const letters = (text.match(/[\u0620-\u064a\u066e-\u06d3]/gu) ?? []).length;
    return letters > 0 && (text.match(URDU_ONLY) ?? []).length / letters > 0.03;
}
export const hasUrdu = text => LETTERS.test(text ?? '');

const plain = word => word.normalize('NFC').replace(/[\u200b-\u200f]/gu, '').replace(/[\u064a\u0649]/gu, '\u06cc').replace(/\u0643/gu, '\u06a9').replace(/\u0768/gu, '\u0646').replace(/[\u0647\u06d5]/gu, '\u06c1');
// Several Urdu letters share one sound, and Hindi writes that sound one way.
export const urduKey = word => plain(word).replace(/[\u064b-\u065f\u0670]/gu, '')
    .replace(/\u0637/gu, '\u062a').replace(/[\u0635\u062b]/gu, '\u0633').replace(/\u062d/gu, '\u06c1')
    .replace(/[\u0630\u0636\u0638]/gu, '\u0632').replace(/[\u0639\u0622]/gu, '\u0627').replace(/\u06c2/gu, '\u06c1');

const TO_URDU = {
    'क': 'ک', 'ख': 'کھ', 'ग': 'گ', 'घ': 'گھ', 'ङ': 'ن', 'च': 'چ', 'छ': 'چھ', 'ज': 'ج', 'झ': 'جھ', 'ञ': 'ن', 'ट': 'ٹ', 'ठ': 'ٹھ', 'ड': 'ڈ', 'ढ': 'ڈھ', 'ण': 'ن',
    'त': 'ت', 'थ': 'تھ', 'द': 'د', 'ध': 'دھ', 'न': 'ن', 'प': 'پ', 'फ': 'پھ', 'ब': 'ب', 'भ': 'بھ', 'म': 'م', 'य': 'ی', 'र': 'ر', 'ल': 'ل', 'व': 'و', 'श': 'ش', 'ष': 'ش', 'स': 'س', 'ह': 'ہ', 'ळ': 'ل',
};
const TO_URDU_DOTTED = { 'क': 'ق', 'ख': 'خ', 'ग': 'غ', 'ज': 'ز', 'फ': 'ف', 'ड': 'ڑ', 'ढ': 'ڑھ', 'स': 'ش', 'य': 'ی' };
const START = { 'अ': 'ا', 'आ': 'آ', 'इ': 'ا', 'ई': 'ای', 'उ': 'ا', 'ऊ': 'او', 'ए': 'ای', 'ऐ': 'ای', 'ओ': 'او', 'औ': 'او', 'ऑ': 'آ' };
const LATER = { 'अ': '', 'आ': 'ا', 'इ': 'ئ', 'ई': 'ئی', 'उ': 'ؤ', 'ऊ': 'ؤ', 'ए': 'ئے', 'ऐ': 'ئے', 'ओ': 'ؤ', 'औ': 'ؤ', 'ऑ': 'ا' };
const SIGNS = { 'ा': 'ا', 'ि': '', 'ी': 'ی', 'ु': '', 'ू': 'و', 'े': 'ی', 'ै': 'ی', 'ो': 'و', 'ौ': 'و', 'ॉ': 'ا', 'ृ': 'ر' };

/** How Urdu would write a Hindi word, for looking it up the other way around. */
export function toUrdu(word) {
    const chars = [...word.normalize('NFD')];
    let out = '';
    for (let i = 0; i < chars.length; i++) {
        const ch = chars[i], last = i === chars.length - 1;
        if (TO_URDU[ch]) {
            const dotted = chars[i + 1] === '\u093c';
            if (dotted)
                i++;
            // A doubled sound is written once.
            const letter = (dotted && TO_URDU_DOTTED[ch]) || TO_URDU[ch];
            if (chars[i + 1] === '\u094d' && TO_URDU[chars[i + 2]]?.[0] === letter[0]) {
                i++;
                continue;
            }
            out += ch === 'य' && 'ेै'.includes(chars[i + 1] ?? '-') && i + 2 === chars.length ? out.endsWith('ا') || out.endsWith('و') ? 'ئ' : 'ی' : letter;
        } else if (START[ch]) {
            out += i === 0 ? START[ch] : LATER[ch];
        } else if (ch in SIGNS) {
            out += last && 'ेै'.includes(ch) ? 'ے' : SIGNS[ch];
        } else if (ch === '\u0902' || ch === '\u0901') {
            out += last ? 'ں' : 'ن';
        }
    }
    return out;
}

const TO_HINDI = {
    'ب': 'ब', 'پ': 'प', 'ت': 'त', 'ط': 'त', 'ٹ': 'ट', 'ث': 'स', 'س': 'स', 'ص': 'स', 'ج': 'ज', 'چ': 'च', 'ح': 'ह', 'ہ': 'ह', 'ۂ': 'ह', 'خ': 'ख़', 'د': 'द', 'ڈ': 'ड', 'ذ': 'ज़', 'ز': 'ज़', 'ض': 'ज़', 'ظ': 'ज़', 'ژ': 'ज़',
    'ر': 'र', 'ڑ': 'ड़', 'ش': 'श', 'غ': 'ग़', 'ف': 'फ़', 'ق': 'क़', 'ک': 'क', 'گ': 'ग', 'ل': 'ल', 'م': 'म', 'ن': 'न',
};
const BREATHY = { 'ब': 'भ', 'प': 'फ', 'त': 'थ', 'ट': 'ठ', 'ज': 'झ', 'च': 'छ', 'द': 'ध', 'ड': 'ढ', 'ड़': 'ढ़', 'क': 'ख', 'ग': 'घ' };
const MARKS = { '\u064e': '', '\u0650': 'ि', '\u064f': 'ु', '\u0670': 'ा' };
const isVowelLetter = ch => ch === 'ا' || ch === 'آ' || ch === 'و' || ch === 'ی' || ch === 'ے' || ch === 'ئ' || ch === 'ؤ';

/** Writes an Urdu word in Hindi letters. Short vowels that were never written come out as "a". */
export function urduToHindi(word) {
    const chars = [...plain(word)];
    let out = '', open = false;                 // open: the last thing written was a consonant still free to take a vowel
    const put = (sign, letter) => {
        out += open ? sign : letter;
        open = false;
    };
    for (let i = 0; i < chars.length; i++) {
        const ch = chars[i], next = chars[i + 1], last = i === chars.length - 1;
        if (TO_HINDI[ch]) {
            if (ch === 'ہ' && last && open && [...out].length > 1) {
                put('ा', 'आ');                  // زمانہ zamana
                continue;
            }
            let c = TO_HINDI[ch];
            if (next === '\u06be') {
                c = BREATHY[c] ?? `${c}्ह`;
                i++;
            }
            if (chars[i + 1] === '\u0651') {
                c = `${c}्${c}`;
                i++;
            }
            out += c;
            open = true;
            if (chars[i + 1] in MARKS) {
                const mark = MARKS[chars[++i]];
                out += mark;
                open = mark === '';
            }
        } else if (ch === 'ں') {
            out += 'ं';
            open = false;
        } else if (ch === 'آ') {
            put('ा', 'आ');
        } else if (ch === 'ا' || ch === 'ع') {
            if (i === 0) {
                if (next in MARKS) {
                    out += { '': 'अ', 'ि': 'इ', 'ु': 'उ', 'ा': 'आ' }[MARKS[next]];
                    i++;
                } else if (next === 'ی' && chars.length > 2) {
                    out += 'ऐ';
                    i++;
                } else if (next === 'و' && chars.length > 2) {
                    out += 'औ';
                    i++;
                } else if (next === 'ا' || next === 'آ') {
                    out += 'आ';
                    i++;
                } else {
                    out += 'अ';
                }
            } else if (ch === 'ع') {
                if (open && !isVowelLetter(next))
                    put('ा', '');
            } else {
                put('ा', 'आ');
            }
        } else if (ch === 'و') {
            if (i === 0 || !open || next === 'ا' || next === 'آ' || next === 'ی' || next === 'ے') {
                out += 'व';
                open = true;
            } else {
                put('ो', 'ओ');
            }
        } else if (ch === 'ی') {
            if (i === 0) {
                out += 'य';
                open = true;
            } else if (next === 'ا' || next === 'آ' || next === 'و') {
                out += `${open ? 'ि' : ''}य`;
                open = true;
            } else {
                // چلیں is chalein, and جائیں is jaayein
                next === 'ں' ? put('े', 'ए') : put('ी', 'ई');
            }
        } else if (ch === 'ے') {
            put('े', 'ए');
        } else if (ch === 'ئ') {
            open = false;
            if (last || !isVowelLetter(next))
                out += 'इ';
        } else if (ch === 'ؤ') {
            open = false;
            out += 'ओ';
        }
    }
    return out;
}
