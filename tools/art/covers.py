"""Draws the made-up record covers for five of the demo songs, and saves them in stage/art.

Everything is painted from formulas and fixed random numbers, so it always gives the same pictures.
Usage: python tools/art/covers.py [people.png]     needs numpy and Pillow
With a picture from people.mjs, that gets packed first: two of the covers show people from it.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ART = Path(__file__).resolve().parents[2] / 'stage' / 'art'
SIZE = 1000


def grid(size):
    """Across and up, both from -1 to 1."""
    y, x = np.mgrid[0:size, 0:size].astype(np.float32)
    return (x / size - .5) * 2, (.5 - y / size) * 2


def noise(size, across, down, seed):
    spots = (np.random.default_rng(seed).random((down, across)) * 255).astype(np.uint8)
    return np.asarray(Image.fromarray(spots).resize((size, size), Image.BICUBIC), np.float32) / 255


def clouds(size, across, down, seed, layers=5):
    """Noise with ever finer detail on top."""
    total = sum(noise(size, int(across * 2 ** i) + 1, int(down * 2 ** i) + 1, seed + i) * .5 ** (i + 1) for i in range(layers))
    return total / (1 - .5 ** layers)


def step(a, b, t):
    k = np.clip((t - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)


def over(below, color, amount):
    return below * (1 - amount) + color * amount


def color(code):
    return np.array([int(code[i:i + 2], 16) / 255 for i in (0, 2, 4)], np.float32)


def save(picture, name, soft, grain, quality):
    small = Image.fromarray((np.clip(picture, 0, 1) * 255).astype(np.uint8)).resize((SIZE, SIZE), Image.LANCZOS)
    done = np.asarray(small.filter(ImageFilter.GaussianBlur(soft)), np.float32) / 255
    done += (np.random.default_rng(3).random((SIZE, SIZE, 1)) - .5) * grain
    Image.fromarray((np.clip(done, 0, 1) * 255).astype(np.uint8)).save(ART / f'{name}.jpg', quality=quality)


def person(number):
    x, y = number % 8 * 256, number // 8 * 384
    return Image.open(ART / 'people.webp').crop((x, y, x + 256, y + 384))


def teeth():
    """Riot, "All Teeth": a grin full of teeth, lit hard from above."""
    n = SIZE
    x, y = grid(n)
    y = y - .30 * x * x + .10  # the grin bends up at the sides
    wide = np.clip(1 - (np.abs(x) / .93) ** 2.4, 0, None)
    top, bottom = .36 * wide ** .55, -.40 * wide ** .60
    mouth = (y < top) & (y > bottom)
    skin = .20 + .22 * noise(n, 9, 9, 1) + .10 * noise(n, 200, 200, 2) + .06 * noise(n, 500, 500, 9)
    picture = np.stack([skin * .95, skin * .80, skin * .74], -1)

    upper, lower = top + .17 * wide ** .5 * (1 + .18 * np.cos(x * 9) * np.exp(-x * x * 9)), bottom - .23 * wide ** .5
    lips = (y < upper) & (y > lower) & ~mouth
    across = np.where(y > 0, (y - top) / np.maximum(upper - top, 1e-3), (bottom - y) / np.maximum(bottom - lower, 1e-3))
    form = np.sqrt(np.clip(1 - (2 * across - 1) ** 2, 0, 1))
    shine = .9 * np.clip(form - .80, 0, 1) * (y < 0) * (noise(n, 120, 9, 5) > .42)
    shade = .10 + .42 * form * (.55 + .6 * noise(n, 240, 7, 3)) + shine
    picture[lips] = np.stack([shade * 1.45, shade * .16, shade * .17], -1)[lips]
    picture[mouth] = np.array([.045, .006, .008])

    def row(up, count, seed):
        rng = np.random.default_rng(seed)
        edges = np.linspace(-.86, .86, count + 1) + np.r_[0, rng.uniform(-.012, .012, count - 1), 0]
        for a, b in zip(edges[:-1], edges[1:]):
            middle, half = (a + b) / 2, (b - a) / 2
            fang = abs(abs(middle) - .40) < .075
            length = (.34 if up else .31) * (1 - .30 * abs(middle) ** 1.4) * (1.30 if fang else 1) * rng.uniform(.94, 1.05)
            u = (x - middle) / half
            v = (top - y) / length if up else (y - bottom) / length
            taper = 1 - (.92 if fang else .30) * np.clip(v, 0, 1) ** (1.5 if fang else 3.0)
            inside = (np.abs(u) < taper * .97) & (v > -.05) & (v < 1 - .10 * (np.abs(u) / np.maximum(taper, .05)) ** 4) & mouth
            k = np.clip(1 - (np.abs(u) / np.maximum(taper, .05)) ** 2.6, 0, 1)
            light = (.30 + .75 * k) * (.62 + .45 * np.clip(v, 0, 1)) * (1 - .55 * abs(middle))
            light += .55 * np.exp(-((u + .32) / .16) ** 2 - ((v - .42) / .22) ** 2)
            light *= .86 + .22 * noise(n, 260, 30, seed + 7)
            gum = (np.clip(1 - v / .15, 0, 1) ** 1.5)[..., None]
            tooth = np.stack([light * .98, light * .93, light * .84], -1) * (1 - gum)
            tooth += np.stack([.34 * k + .10, .03 * k + .01, .04 * k + .01], -1) * gum
            picture[inside] = tooth[inside]
    row(False, 11, 11)
    row(True, 10, 21)
    # "y" was bent for the mouth, and the light falls straight
    straight = grid(n)[1]
    picture *= np.clip(1.12 - .62 * (x * x + (straight * .9) ** 2), .05, 1.2)[..., None]
    done = Image.fromarray((np.clip(picture, 0, 1) ** (1 / 1.55) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.1))
    done.save(ART / 'teeth.jpg', quality=90)


def thousand():
    """Encore, "Ten Thousand": ten thousand dots make a sun, with one hand in front of it."""
    n = 1500
    x, y = grid(n)
    violet, lime = np.array([.47, .09, .88]), np.array([.80, 1., .10])
    light = (.05 + .36 * np.clip(.5 - y * .55, 0, 1)) * (.8 + .4 * noise(n, 6, 6, 2))
    picture = np.array([.060, .015, .12]) + (violet - .02) * light[..., None]
    gap = .0205
    dot_x, dot_y = np.round(x / gap) * gap, np.round(y / gap) * gap
    far = np.hypot(dot_x, dot_y - .10) / .78
    size = gap * np.clip(.66 - .62 * np.clip((far - .42) / .62, 0, 1) ** 1.6, 0, 1) * (far < 1.05)
    dots = np.clip((size - np.hypot(x - dot_x, y - dot_y)) * n / 2 + .5, 0, 1)[..., None]
    picture = picture * (1 - dots) + lime * dots * (.86 + .14 * np.clip(y + .5, 0, 1))[..., None]
    width = 1125
    hand = person(16).getchannel('A').resize((width, int(width * 1.5)), Image.LANCZOS).filter(ImageFilter.GaussianBlur(width / 300))
    hand = hand.point(lambda v: max(0, min(255, int((v - 110) * 7))))
    full = Image.new('L', (n, n))
    full.paste(hand, (248, 315))
    save(over(picture, np.array([.035, .012, .10]), np.asarray(full, np.float32)[..., None] / 255), 'thousand', .6, .06, 90)


def green_light():
    """Overdrive, "Every Light Green": the lights of a street, stretched by speed."""
    n = 1500
    x, y = grid(n)
    dx, dy = x - .16, y - .12
    angle, far = np.arctan2(dy, dx), np.hypot(dx, dy)
    picture = np.zeros((n, n, 3), np.float32)
    picture[:] = np.array([.004, .018, .05])
    picture += np.array([0., .30, .70]) * np.exp(-far * 2.2)[..., None] * .35
    rng = np.random.default_rng(9)
    for i in range(150):
        at, wide = rng.uniform(-np.pi, np.pi), rng.uniform(.0025, .016) * (2.2 if i % 9 == 0 else 1)
        start = rng.uniform(.06, .5)
        red = rng.random() < .74
        off = np.abs((angle - at + np.pi) % (2 * np.pi) - np.pi)
        line = np.clip(1.4 - off / wide, 0, 1) * np.clip((far - start) / .05, 0, 1) * np.exp(-np.clip(far - start, 0, 9) * rng.uniform(.3, 1.6))
        glow = np.exp(-off / wide * .35) * .16 * np.clip((far - start) / .1, 0, 1)
        core = (np.clip(1 - off / wide * 1.6, 0, 1) * line * .35)[..., None]
        tone = np.array([1., .07, .16]) if red else np.array([0., .60, 1.])
        picture += (tone * (line + glow)[..., None] + np.array([1., .8, .8]) * core) * rng.uniform(.5, 1.1)
    sun = np.clip((.36 - far) * n / 2 / 2, 0, 1)[..., None]
    picture = picture * (1 - sun) + np.array([1., .06, .17]) * (.82 + .5 * np.clip(dy * 2.4 + .4, 0, 1))[..., None] * sun
    save(np.clip(picture, 0, 1) ** .82, 'green-light', .6, .06, 90)


def air():
    """Helium, "Lighter Than Air": a flower in a very good mood."""
    n = 2000
    x, y = grid(n)
    ink, cream = color('14104a'), color('fff4e4')
    y = y - .06
    angle, far = np.arctan2(y, x), np.hypot(x, y)
    picture = np.zeros((n, n, 3), np.float32) + color('ff2a8a')
    picture = over(picture, color('ff5aa6'), step(-.06, .06, np.sin(angle * 14 + .3))[..., None])
    for base, tone, wave, seed in [(-.50, '2430ff', .075, 1.), (-.74, '1a1fd0', .06, 2.4)]:
        picture = over(picture, color(tone), step(.006, -.006, grid(n)[1] - base - wave * np.sin(x * 4.4 + seed * 2.))[..., None])

    def petals(grow, dx=0, dy=0):
        a, r = np.arctan2(y - dy, x - dx), np.hypot(x - dx, y - dy)
        turn = np.pi / 4
        q = (a + np.pi / 8 + 8 * np.pi) % turn - turn / 2
        edge = np.hypot((r * np.cos(q) - .40) / (.285 + grow), r * np.sin(q) / (.178 + grow))
        return np.maximum(step(1.01, .99, edge), (r < .3) * 1.)[..., None]

    def disc(cx, cy, rx, ry, soft=.008):
        return step(1 + soft / min(rx, ry), 1 - soft / min(rx, ry), np.hypot((x - cx) / rx, (y - cy) / ry))[..., None]
    picture = over(picture, ink, petals(.030, .022, -.030))
    picture = over(picture, ink, petals(.022))
    picture = over(picture, cream * (1 - .10 * step(.1, .75, far))[..., None], petals(0))
    picture = over(picture, ink, disc(0, 0, .292, .292))
    picture = over(picture, color('ffc51c'), disc(0, 0, .270, .270))
    picture = over(picture, color('ffdf62'), disc(-.05, .06, .150, .140, .07) * .7)
    for side in (-1, 1):
        picture = over(picture, ink, disc(side * .092, .060, .030, .056))
        picture = over(picture, cream, disc(side * .092 - .008, .082, .010, .016))
        picture = over(picture, color('ff5a78'), disc(side * .168, -.040, .044, .032, .02) * .85)
    smile = step(.012, .006, np.abs(np.hypot(x, y + .005) - .150) - .008) * (y < -.052)
    save(over(picture, ink, smile[..., None]), 'air', .5, .03, 91)


def moon():
    """Darkroom, "Don't Turn the Light On": somebody in the sea at night, looking at the moon."""
    n, sea = 2000, -.30
    x, y = grid(n)
    sky = np.clip(.030 + .16 * np.exp(-np.hypot(x, y - .22) * 1.25) + .05 * clouds(n, 4, 3, 40) * step(-.2, .9, y), 0, 1)
    far = np.hypot(x - .02, y - .24) / .60
    disc = step(1.004, .996, far)
    face = .93 - .30 * step(.44, .62, clouds(n, 5, 5, 11)) - .10 * clouds(n, 26, 26, 21)
    rng = np.random.default_rng(5)
    for _ in range(90):
        a, d, wide = rng.uniform(0, 6.283), np.sqrt(rng.random()) * .55, .005 + .036 * rng.random() ** 5
        e = np.hypot(x - .02 - np.cos(a) * d, y - .24 - np.sin(a) * d) / wide
        face += .035 * np.exp(-((e - 1) / .30) ** 2) - .035 * step(1.1, .5, e) + (.10 * np.exp(-e * .55) if wide > .030 else 0)
    face *= .80 + .20 * np.sqrt(np.clip(1 - far * far, 0, 1))
    light = sky * (1 - disc) + face * disc
    light += .34 * np.exp(-np.clip(far - 1, 0, 9) * 5.) * (1 - disc)
    light *= 1 - .55 * step(.50, .74, clouds(n, 3, 9, 60)) * step(-.35, .3, y) * step(.75, .1, y)

    # The water: ripples get flatter and closer together towards the horizon.
    deep = np.clip(sea - y, 1e-4, 9)
    away = .22 / deep
    big = [clouds(n, k, k, seed, 4) for k, seed in ((64, 70), (120, 80))]

    def pick(waves, a, b):
        return waves[(b % 1 * (n - 1)).astype(int), (a % 1 * (n - 1)).astype(int)]
    wave = pick(big[0], x * away * .13 + .5, away * .55) * .6 + pick(big[1], x * away * .21 + .2, away * 1.05 + .3) * .4
    path = np.exp(-((x - .02) / (.20 + .55 * deep)) ** 2)
    water = .016 + .05 * np.exp(-deep * 2.) + path * (.95 * step(.505, .60, wave) + .10 * step(.42, .5, wave)) * (.55 + .45 * np.exp(-deep * 1.2))
    light = np.where(y < sea, water, light)
    light += .22 * np.exp(-np.abs(y - sea) * 34.) * np.exp(-((x - .02) / .75) ** 2)

    # The figure, lit from behind, and its reflection.
    wide = 1000
    full = Image.new('RGBA', (n, n))
    full.paste(person(1).resize((wide, int(wide * 1.5)), Image.LANCZOS), (n // 2 - wide // 2 + 20, 690))
    body = np.asarray(full, np.float32) / 255
    facing = body[..., :3] * 2 - 1
    facing /= np.maximum(np.linalg.norm(facing, axis=2, keepdims=True), 1e-4)
    line = -.735 + .012 * (clouds(n, 30, 30, 90) - .5)
    rim = np.clip(1 - np.abs(facing[..., 2]), 0, 1) ** 2.6 * (.35 + .65 * np.clip(facing[..., 1] * .8 + .45, 0, 1))
    tone = .012 + .95 * rim * step(-.8, -.1, y)
    shape = step(.35, .75, body[..., 3]) * step(line - .004, line + .004, y)
    wet = np.asarray(Image.fromarray((np.clip(shape, 0, 1) * 255).astype(np.uint8)).transpose(Image.FLIP_TOP_BOTTOM), np.float32) / 255
    wet = np.roll(wet, int((1 + line.mean()) * n) - n, axis=0) * (y < line)
    column = np.mgrid[0:n, 0:n].astype(np.float32)[1]
    wet = np.take_along_axis(wet, np.clip(column + (wave - .5) * 190 * (n / 1000) * .5, 0, n - 1).astype(int), axis=1)
    light = light * (1 - .80 * wet * (y < line))
    light = light * (1 - shape) + tone * shape
    ring = np.hypot(x - .02, (y - line) * 4.2)
    light += .22 * (y < line + .004) * step(.5, .75, np.sin(ring * 46.)) * np.exp(-((ring - .34) / .16) ** 2)

    light = np.clip(light, 0, 1.2)
    picture = np.stack([
        np.clip(light * 1.30, 0, 1) ** .85, np.clip(light * .92 - .16, 0, 1) ** 1.35 * .78, np.clip(light * .88 - .20, 0, 1) ** 1.5 * .66,
    ], axis=2)
    picture[..., 0] = np.maximum(picture[..., 0], .035)
    save(picture, 'moon', .8, .07, 91)


if __name__ == '__main__':
    if len(sys.argv) > 1:
        Image.open(sys.argv[1]).save(ART / 'people.webp', quality=88, alpha_quality=92, method=6)
    for draw in (teeth, thousand, green_light, air, moon):
        draw()
        print(draw.__name__)
