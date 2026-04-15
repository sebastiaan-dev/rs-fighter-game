import json
import math
from pathlib import Path

from PIL import Image

TILES_DIR = Path(
    "crates/game/assets/tiles/pixel_50x50"
)  # folder of individual tile pngs
OUT_IMAGE = Path("crates/game/assets/tiles.png")
OUT_META = Path("crates/game/assets/tiles.json")  # maps filename → index

TILE_W = 50
TILE_H = 50

# Collect and sort so the index order is deterministic
paths = sorted(TILES_DIR.glob("*.png"))
count = len(paths)
cols = math.ceil(math.sqrt(count))  # roughly square atlas
rows = math.ceil(count / cols)

atlas = Image.new("RGBA", (cols * TILE_W, rows * TILE_H), (0, 0, 0, 0))
index_map = {}

for i, path in enumerate(paths):
    tile = Image.open(path).convert("RGBA")

    # If the source has no alpha, treat pure white as transparent
    if tile.mode == "RGB":
        tile = tile.convert("RGBA")
        r, g, b, a = tile.split()
        # uncomment if background is white:
        # mask = Image.eval(r, lambda x: 0 if x > 250 else 255)
        # tile.putalpha(mask)

    col = i % cols
    row = i // cols
    atlas.paste(tile, (col * TILE_W, row * TILE_H))
    index_map[path.stem] = i  # e.g. "isometric_pixel_0230" → 42

atlas.save(OUT_IMAGE)
with open(OUT_META, "w") as f:
    json.dump(index_map, f, indent=2, sort_keys=True)

print(f"Wrote {count} tiles → {cols}x{rows} atlas ({atlas.width}x{atlas.height}px)")
print(f"Index map → {OUT_META}")
