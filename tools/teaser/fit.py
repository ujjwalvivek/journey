"""Fits the sound of a recording to its frames (record.sh): fit.py TIMES IN.wav START OUT.wav

TIMES: when each frame was drawn. START: when the sound begins, on the same clock. Frame n
is shown at n sixtieths of a second, so the sound that was heard then is put there.
"""
import os
import sys
import wave

import numpy as np

LAG = float(os.environ.get("LAG", 0.065))  # from the game to the recorder

times, heard, start, out = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
drawn = np.loadtxt(times)
with wave.open(heard) as w:
    rate = w.getframerate()
    sound = np.frombuffer(w.readframes(w.getnframes()), "<i2").reshape(-1, w.getnchannels())
shown = np.arange(len(drawn)) / 60
at = np.interp(np.arange(int(len(drawn) / 60 * rate)) / rate, shown, drawn - start + LAG) * rate
fitted = np.stack([np.interp(at, np.arange(len(sound)), c, 0, 0) for c in sound.T], 1)
with wave.open(out, "wb") as w:
    w.setparams((sound.shape[1], 2, rate, 0, "NONE", ""))
    w.writeframes(fitted.round().astype("<i2").tobytes())
print(f"{len(drawn)} frames, {(drawn[-1] - drawn[0]) - shown[-1]:+.2f} s slow, start {drawn[0] - start:.2f}")
