# Reassembling container pictures from a .fmp12 file

fmptools (`fmp2json` / `fmp2sqlite`) dumps tables only; pictures stored in
container fields stay inside the `.fmp12` and there is no supported CLI to
export them. They can still be recovered from the raw file. Recipe observed
while porting the Claris sample app 0133 (絵合わせ) -- nine card faces, a
card back, logo and title art all came out of one `.fmp12`.

## Where the bytes are

Container bitmaps are stored as a sequence of small chunks, not one blob:

```
chunk code 0x07 | segment_index (1 byte) | length (2 bytes, big-endian) | ~1000 bytes of data
```

Two traps:

1. **Do not concatenate in B-tree order.** The B-tree leaf order is not the
   file order, and the chunks of one picture can be scattered across the
   file. Reassembling in B-tree order produced corrupt images every time.
   Walk the file's blocks **in file order** (`file->blocks[]` in fmptools
   terms), collect each object's `0x07` segments as they appear, then group
   by `segment_index` and concatenate.
2. **Some blobs end with a header-less zlib tail.** A few pictures end with
   a raw deflate stream with no zlib header, so plain `zlib.decompress`
   fails. Recovery: feed the stream into a
   `zlib.decompressobj()` **primed** from the last known-good offset and try
   `decompressobj.decompress(data)` at every candidate start offset until
   one yields a plausible image tail. (Offsets found this way on 0133:
   `0xeb412`, `0x5e025`.)

Not every object is recoverable: an object with no complete segment set in
the file is gone. Log each object's segment inventory before concluding
that -- a missing segment more often means the block walk skipped a block
type than that the data is absent.

## Working skeleton

```python
import struct, zlib
from collections import defaultdict

segs = defaultdict(dict)          # obj_id -> {segment_index: bytes}
for block in walk_blocks_in_file_order(raw):      # fmptools block walk
    if block.code == 0x07:
        idx = block.data[0]
        segs[block.obj_id][idx] = block.data[3:3 + int.from_bytes(block.data[1:3], "big")]

def reassemble(obj_id):
    parts = [segs[obj_id][i] for i in sorted(segs[obj_id])]
    return b"".join(parts)

def strip_zlib_tail(blob, known_good):
    """Return blob up to the last decodable offset + the decoded tail."""
    d = zlib.decompressobj()
    out = d.decompress(blob[known_good:])   # primed from known_good
    if out:
        return blob[:known_good], out
    for off in range(known_good, len(blob)):
        try:
            d = zlib.decompressobj()
            out = d.decompress(blob[off:])
            if out:
                return blob[:off], out
        except zlib.error:
            continue
    return blob, b""
```

Write the reassembled bytes out and verify each file opens as an image
(`PIL.Image.open(...).verify()`) before trusting the extraction.

## Also worth knowing

- `fmp2json` takes **two** arguments (input file and output directory);
  a single argument fails silently.
- Dumped text values can carry FileMaker Private Use Area characters
  (U+E000-U+F8FF) marking formatting/value-list state; strip the range
  before comparing seeded records with on-screen literals.
- Keep the surveyed `.fmp12` out of the published port repository and
  attribute the original author.
