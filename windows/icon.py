"""The app's icon as Windows wants it: icon.py <png> <ico>."""

import sys

from PIL import Image

Image.open(sys.argv[1]).convert("RGBA").save(sys.argv[2], sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
