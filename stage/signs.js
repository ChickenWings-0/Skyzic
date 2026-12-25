// Shop signs for a street that belongs to one song: they carry its words, its title and its artist.
//
// They're drawn once per song into one big picture, in amounts of the show's three colors:
//   red = accent   green = near white   blue = deep

export const SHEET = [2048, 2304];
// Where each kind of sign sits: x, y, width, height, and how many are next to each other in a row.
const KINDS = {
    tall: { x: 0, y: 0, w: 128, h: 768, across: 16, count: 16 },
    wide: { x: 0, y: 768, w: 512, h: 128, across: 4, count: 16 },
    square: { x: 0, y: 1280, w: 256, h: 256, across: 8, count: 16 },
    neon: { x: 0, y: 1792, w: 512, h: 256, across: 4, count: 8 },
};
const PLAIN = new Set('the and you your yours for with that this but not are was were its from they them then than have has had just like what when who how all can could will would our out off into over under her his him she there here been being some too very got get gonna wanna'.split(' '));
const HOUSE = ['OPEN', 'HOTEL', '24H', 'LIVE', 'CLUB', 'NOODLES', 'TAXI', 'ARCADE', 'RECORDS', 'BAR'];
const JOINED = /[\u0590-\u109f\u1780-\u17ff\ufb1d-\ufdff\ufe70-\ufefc]/u;
const A = '#f00', W = '#0f0', D = '#00f', K = '#000', A2 = '#500', D2 = '#005', W2 = '#040';
const FONTS = {
    chunky: '400 100px "Dela Gothic One"', narrow: '400 100px "League Gothic"', plain: '800 100px "Inter Tight"', fast: 'italic 900 100px "Kanit"',
};

export const place = (kind, i) => {
    const k = KINDS[kind];
    i %= k.count;
    return [k.x + i % k.across * k.w, k.y + Math.floor(i / k.across) * k.h, k.w, k.h];
};

// The song's most telling words, longest-lived first.
function wordsOf(show) {
    const worth = new Map();
    const add = (text, points) => {
        for (const raw of (text ?? '').split(/\s+/)) {
            const w = raw.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, ''), n = [...w].length;
            if (n >= 2 && n <= 12 && !w.includes('.') && !PLAIN.has(w.toLowerCase()))
                worth.set(w.toUpperCase(), (worth.get(w.toUpperCase()) ?? 0) + points * (n > 3 ? 1 : 0.4));
        }
    };
    show.lines.forEach(l => add(l.text, l.chorus ? 2 : 1));
    add(show.title, 6);
    add(show.artist, 4);
    return [...worth].sort((a, b) => b[1] - a[1]).map(([w]) => w).slice(0, 24);
}

export function drawSigns(show, random) {
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = SHEET;
    const c = canvas.getContext('2d', { willReadFrequently: true });
    c.fillStyle = K;
    c.fillRect(0, 0, ...SHEET);
    c.textAlign = 'center';
    c.textBaseline = 'alphabetic';
    const own = wordsOf(show), words = own.length < 6 ? [...own, ...HOUSE] : own;
    const say = i => words[i % words.length], house = i => HOUSE[i % HOUSE.length];
    const glow = (tone, size) => {
        c.shadowColor = tone;
        c.shadowBlur = size;
    };

    // Text squeezed into a box, by its real ink and not its line height.
    const write = (text, font, x, y, w, h, tone, { most = 1.5, line = 0 } = {}) => {
        c.save();
        c.font = FONTS[font];
        const m = c.measureText(text), tall = m.actualBoundingBoxAscent + m.actualBoundingBoxDescent, wide = m.actualBoundingBoxLeft + m.actualBoundingBoxRight;
        const ky = Math.min(h / tall, w / wide * most), kx = Math.min(w / wide, ky * most);
        c.translate(x + w / 2, y + h / 2);
        c.scale(kx, ky);
        const at = [(m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2];
        if (line) {
            c.strokeStyle = tone;
            c.lineWidth = line / ky;
            c.lineJoin = 'round';
            c.strokeText(text, ...at);
        } else {
            c.fillStyle = tone;
            c.fillText(text, ...at);
        }
        c.restore();
    };
    const frame = (x, y, w, h, inset, tone, size, round = 10) => {
        c.save();
        glow(tone, 14);
        c.strokeStyle = tone;
        c.lineWidth = size;
        c.beginPath();
        c.roundRect(x + inset, y + inset, w - 2 * inset, h - 2 * inset, round);
        c.stroke();
        c.restore();
    };
    const icon = (kind, x, y, r, tone) => {
        c.save();
        c.translate(x, y);
        c.fillStyle = c.strokeStyle = tone;
        c.lineWidth = r * 0.24;
        c.lineJoin = c.lineCap = 'round';
        c.beginPath();
        if (kind === 'star') {
            for (let i = 0; i < 10; i++)
                c.lineTo(Math.sin(i * Math.PI / 5) * r * (i % 2 ? 0.45 : 1), -Math.cos(i * Math.PI / 5) * r * (i % 2 ? 0.45 : 1));
            c.fill();
        } else if (kind === 'moon') {
            c.arc(0, 0, r, 0.5, Math.PI * 2 - 1.5);
            c.arc(r * 0.42, -r * 0.2, r * 0.78, Math.PI * 2 - 1.7, 0.75, true);
            c.fill();
        } else if (kind === 'heart') {
            c.moveTo(0, r * 0.95);
            c.bezierCurveTo(-r * 1.7, -r * 0.3, -r * 0.7, -r * 1.25, 0, -r * 0.35);
            c.bezierCurveTo(r * 0.7, -r * 1.25, r * 1.7, -r * 0.3, 0, r * 0.95);
            c.fill();
        } else if (kind === 'note') {
            c.ellipse(-r * 0.35, r * 0.6, r * 0.42, r * 0.32, -0.4, 0, 7);
            c.fill();
            c.fillRect(-r * 0.04, -r, r * 0.16, r * 1.6);
            c.beginPath();
            c.moveTo(r * 0.06, -r);
            c.quadraticCurveTo(r * 0.2, -r * 0.4, r * 0.75, -r * 0.25);
            c.stroke();
        } else if (kind === 'bolt') {
            [[0.2, -1], [-0.6, 0.15], [-0.05, 0.15], [-0.25, 1], [0.6, -0.2], [0.05, -0.2]].forEach(p => c.lineTo(p[0] * r, p[1] * r));
            c.fill();
        } else if (kind === 'arrow') {
            [[-0.9, -0.28], [0.1, -0.28], [0.1, -0.75], [1, 0], [0.1, 0.75], [0.1, 0.28], [-0.9, 0.28]].forEach(p => c.lineTo(p[0] * r, p[1] * r));
            c.fill();
        } else if (kind === 'bowl') {
            c.arc(0, 0, r * 0.95, 0, Math.PI);
            c.fill();
            for (const s of [-0.4, 0, 0.4]) {
                c.beginPath();
                c.moveTo(s * r, -r * 0.2);
                c.quadraticCurveTo((s + 0.22) * r, -r * 0.5, s * r, -r * 0.9);
                c.lineWidth = r * 0.12;
                c.stroke();
            }
        } else {
            c.arc(0, 0, r * 0.8, 0, 7);
            c.stroke();
        }
        c.restore();
    };
    const ICONS = ['star', 'moon', 'note', 'heart', 'bolt', 'bowl', 'ring', 'arrow'];
    // Every sign keeps to its own patch of the sheet.
    const inside = (kind, i, draw) => {
        const [x, y, w, h] = place(kind, i);
        c.save();
        c.beginPath();
        c.rect(x + 1, y + 1, w - 2, h - 2);
        c.clip();
        draw(x, y, w, h);
        c.restore();
    };
    const back = (x, y, w, h, tone) => {
        c.fillStyle = tone;
        c.fillRect(x, y, w, h);
    };

    // Tall ones, with the letters stacked. Scripts whose letters join run sideways instead.
    const TALL = [[A, W, 'chunky'], [W, A, 'narrow'], [K, W, 'chunky', A], [D, W, 'plain'], [W, K, 'chunky'], [K, A, 'narrow', D], [A2, W, 'narrow', A], [W, D, 'chunky'], [D2, W, 'chunky', D], [A, K, 'plain'], [K, D, 'chunky', W], [W, A, 'plain'], [A, W, 'narrow', W], [K, W, 'plain', D]];
    TALL.forEach(([bg, ink, font, edge], i) => inside('tall', i, (x, y, w, h) => {
        back(x, y, w, h, bg);
        const text = i % 5 === 4 ? house(i) : say(i), letters = [...text], mark = letters.length < 8 && i % 3 !== 1;
        let top = 26, bottom = h - 26;
        if (mark) {
            const flip = i % 2;
            back(x, y, w, 112, flip ? ink : bg);
            icon(ICONS[i % 8], x + w / 2, y + 60, 34, flip ? bg === ink ? K : bg : ink);
            top = 126;
        }
        if (i % 4 === 0) {
            back(x + 14, y + h - 62, w - 28, 44, ink);
            write(['2F', 'B1', '3F', '24H'][i / 4 % 4], 'plain', x + 22, y + h - 54, w - 44, 28, bg);
            bottom = h - 78;
        }
        if (edge)
            frame(x, y, w, h, 9, edge, 6);
        c.save();
        if (bg === K)
            glow(ink, 16);
        if (JOINED.test(text) || letters.length > 9) {
            c.translate(x + w / 2, y + (top + bottom) / 2);
            c.rotate(Math.PI / 2);
            write(text, font, -(bottom - top) / 2, -w * 0.33, bottom - top, w * 0.66, ink, { most: 1.2 });
        } else {
            const step = Math.min((bottom - top) / letters.length, 150), from = (top + bottom - step * letters.length) / 2;
            letters.forEach((ch, n) => write(ch, font, x + w * 0.17, y + from + step * (n + 0.07), w * 0.66, step * 0.86, ink, { most: 2.4 }));
        }
        c.restore();
    }));
    // A drinks machine, three times over, and a strip of chasing bulbs.
    inside('tall', 14, (x, y, w, h) => {
        for (let n = 0; n < 3; n++) {
            const t = y + n * 256, tone = [A, D, W][n];
            back(x, t, w, 256, tone === W ? W : tone);
            back(x + 8, t + 34, w - 16, 128, '#0a0');
            for (let row = 0; row < 3; row++) {
                for (let k = 0; k < 7; k++) {
                    back(x + 13 + k * 15, t + 42 + row * 40, 10, 28, random() < 0.5 ? A : random() < 0.5 ? D : '#030');
                    back(x + 15 + k * 15, t + 38 + row * 40, 6, 5, K);
                }
                back(x + 8, t + 72 + row * 40, w - 16, 4, '#060');
            }
            back(x + 8, t + 170, w - 16, 74, '#010');
            back(x + 22, t + 204, w - 60, 28, '#000');
            back(x + w - 30, t + 176, 14, 24, '#0f0');
            write(say(n + 2), 'plain', x + 10, t + 8, w - 20, 18, tone === W ? A : W);
        }
    });
    inside('tall', 15, (x, y, w, h) => {
        back(x, y, w, h, A2);
        for (let n = 0; n < 24; n++) {
            for (let k = 0; k < 4; k++) {
                c.fillStyle = W;
                c.beginPath();
                c.arc(x + 16 + k * 32, y + 16 + n * 32, 9, 0, 7);
                c.fill();
            }
        }
    });

    const WIDE = [[A, W, 'chunky'], [W, K, 'plain'], [K, W, 'narrow', A], [D, W, 'chunky'], [W, A, 'chunky'], [K, A, 'fast', A], [A2, W, 'plain'], [W, D, 'narrow'], [D2, W, 'fast', D], [A, W, 'narrow'], [K, D, 'chunky', D], [W, K, 'chunky'], [D, W, 'narrow'], [K, W, 'plain', D], [A, K, 'chunky'], [W, A, 'fast']];
    WIDE.forEach(([bg, ink, font, edge], i) => inside('wide', i, (x, y, w, h) => {
        back(x, y, w, h, bg);
        let from = x + 26, room = w - 52;
        if (i % 3 !== 2) {
            const right = i % 2;
            back(right ? x + w - 128 : x, y, 128, h, i % 4 < 2 ? ink : bg);
            icon(ICONS[(i + 3) % 8], right ? x + w - 64 : x + 64, y + h / 2, 40, i % 4 < 2 ? bg : ink);
            from = right ? x + 24 : x + 144;
            room = w - 168;
        }
        const text = i === 1 && show.artist && show.artist.length < 18 ? show.artist.toUpperCase() : i % 6 === 5 ? house(i) : say(i + 3), small = i % 4 === 1;
        if (bg === K)
            glow(ink, 14);
        write(text, font, from, y + 20, room, small ? h - 62 : h - 40, ink, { most: 1.7 });
        c.shadowBlur = 0;
        if (small)
            write(`${house(i + 1)}  ${say(i)}  ${house(i + 4)}`, 'plain', from, y + h - 32, room, 14, ink);
        if (edge)
            frame(x, y, w, h, 8, edge, 6);
    }));

    const SQUARE = [[A, W], [W, A], [K, W, A], [D, W], [W, K], [K, A, D], [A2, W, W], [W, D], [D, W, W], [K, W, D], [A, K], [W, A], [K, D, W], [A, W, W], [D2, W, D], [W, K]];
    SQUARE.forEach(([bg, ink, edge], i) => inside('square', i, (x, y, w, h) => {
        back(x, y, w, h, bg);
        const font = ['chunky', 'narrow', 'plain', 'fast'][i % 4];
        if (bg === K)
            glow(ink, 16);
        if (i % 4 === 1) {
            icon(ICONS[i >> 2], x + w / 2, y + 100, 64, ink);
            write(house(i), 'plain', x + 30, y + 192, w - 60, 34, ink);
        } else if (i % 4 === 3) {
            c.fillStyle = ink;
            c.beginPath();
            c.arc(x + w / 2, y + h / 2, 104, 0, 7);
            c.fill();
            write(['24H', 'BAR', 'LIVE', 'OPEN'][i >> 2], 'chunky', x + 50, y + 84, w - 100, 88, bg, { most: 1.3 });
        } else {
            write(say(i + 5), font, x + 20, y + 26, w - 40, 128, ink, { most: 2.2 });
            back(x + 20, y + 170, w - 40, 6, ink);
            write(house(i + 2), 'plain', x + 24, y + 192, w - 48, 38, ink, { most: 1.4 });
        }
        c.shadowBlur = 0;
        if (edge)
            frame(x, y, w, h, 12, edge, 8, 18);
    }));

    // Big ones bent out of glass tube, one of them round an icon.
    [[A, W, 'chunky'], [D, W, 'fast'], [W, A, 'chunky'], [A, D, 'fast'], [D, A, 'narrow'], [W, D, 'fast'], [A, W, 'narrow'], [D, W, 'chunky']].forEach(([one, two, font], i) => inside('neon', i, (x, y, w, h) => {
        back(x, y, w, h, i % 2 ? '#000' : '#100');
        const title = show.title && show.title.length <= 14 ? show.title.toUpperCase() : say(0), text = i ? say(i) : title, core = i % 4 === 3 ? D : W;
        const plan = i % 4, box = plan === 2 ? [x + 200, y + 66, w - 240, 122] : plan === 1 ? [x + 40, y + 58, w - 80, 140] : [x + 44, y + 44, w - 88, 122];
        c.save();
        glow(one, 24);
        write(text, font, ...box, one, { most: 1.6, line: 14 });
        glow(two, 10);
        write(text, font, ...box, core, { most: 1.6, line: 4 });
        glow(two, 14);
        if (plan === 2) {
            icon(ICONS[i % 8], x + 116, y + 128, 62, two);
            frame(x + 40, y + 52, 152, 152, 0, one, 7, 76);
        } else if (plan !== 1) {
            write(house(i * 3 + 1), 'plain', x + 130, y + 190, w - 260, 26, two, { most: 1.4 });
            icon(ICONS[i % 8], x + 86, y + 204, 20, two);
            icon(ICONS[i % 8], x + w - 86, y + 204, 20, two);
        }
        c.restore();
        if (plan !== 1)
            frame(x, y, w, h, 14, two, 7, 26);
        else
            for (const [k, t] of [[22, two], [34, one], [h - 34, one], [h - 22, two]])
                frame(x + 20, y + k, w - 40, 1, 0, t, 5, 0);
    }));
    return canvas;
}

// How much of each color a sign gives off on average.
export function lightOf(canvas) {
    const small = document.createElement('canvas');
    small.width = 128;
    small.height = 144;
    const s = small.getContext('2d', { willReadFrequently: true });
    s.imageSmoothingQuality = 'high';
    s.drawImage(canvas, 0, 0, 128, 144);
    const px = s.getImageData(0, 0, 128, 144).data, k = 128 / SHEET[0];
    return (kind, i) => {
        const [x, y, w, h] = place(kind, i).map(v => Math.round(v * k)), sum = [0, 0, 0];
        for (let b = y; b < y + h; b++)
            for (let a = x; a < x + w; a++)
                sum.forEach((_, n) => sum[n] += px[(b * 128 + a) * 4 + n] / 255);
        return sum.map(v => v / w / h);
    };
}
