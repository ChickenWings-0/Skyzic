"""Writes a drum loop as raw 32-bit float samples: drums.py BPM SECONDS OUT"""
import array, math, random, sys
bpm, seconds, rate = float(sys.argv[1]), int(sys.argv[2]), 48000
random.seed(1)
beat = 60 / bpm
one = array.array("f")
bar = int(rate * beat * 4)
for i in range(bar):
    t = i / rate
    b, off = t % beat, (t + beat / 2) % beat
    v = 0.6 * math.sin(2 * math.pi * 55 * b) * math.exp(-b * 18) + 0.06 * random.uniform(-1, 1) * math.exp(-off * 60) + 0.05 * math.sin(2 * math.pi * 440 * t)
    one.append(v)
with open(sys.argv[3], "wb") as f:
    for _ in range(int(seconds / (beat * 4)) + 1):
        one.tofile(f)
