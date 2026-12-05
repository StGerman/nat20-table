#!/usr/bin/env python3
"""Colour check for plates: warm share and mean saturation, to compare a new set with the accepted picks.

Usage: python3 gamut.py <image or folder> [...]
Warm pixel = hue 0-70 or 340-360 degrees, saturation >= 0.15, value >= 0.15.
"""
import sys, os, colorsys
from PIL import Image

def stats(path):
    im = Image.open(path).convert("RGB"); im.thumbnail((256, 256))
    px = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata()); warm = 0; sat = 0.0
    for r, g, b in px:
        h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
        sat += s; d = h * 360
        if s >= 0.15 and v >= 0.15 and (d <= 70 or d >= 340): warm += 1
    return warm / len(px), sat / len(px)

files = []
for a in sys.argv[1:]:
    files += [os.path.join(a, f) for f in sorted(os.listdir(a)) if f.lower().endswith((".png", ".jpg", ".jpeg"))] if os.path.isdir(a) else [a]
tw = ts = 0.0
for f in files:
    w, s = stats(f); tw += w; ts += s
    print(f"{w:.2f} warm  {s:.2f} sat  {os.path.basename(f)}")
if files: print(f"{tw/len(files):.2f} warm  {ts/len(files):.2f} sat  MEAN of {len(files)}")
