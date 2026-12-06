# Reassembling container pictures from a .fmp12 file

fmptools (`fmp2json` / `fmp2sqlite`) dumps tables only; pictures stored in
container fields stay inside the `.fmp12` and there is no supported CLI to
export them. They can still be recovered from the raw file with the recipes
below; one `.fmp12` can hold every picture an application uses (card faces,
logos, title art).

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
   one yields a plausible image tail.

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

## JPEG streams stored under a path key

A second variant stores camera JPEGs with no zlib wrapping anywhere. Differences
from the recipe above:

* The picture bytes are addressed by a **full path key**, not a small
  object id: the JPEG streams live under the sub-path whose key is
  `0x4A504547` ("JPEG"), and grouping must use the **whole path**, not
  its last component -- two different objects can share a prefix.
* The segment payloads are stored **RAW** (no XOR 0x5A, no deflate);
  every assembled stream starts directly with a valid magic
  (`ffd8ffe0`).
* Segment chunks still use code `0x07` with
  `segment_index (1 byte) | length (2 bytes BE) | payload`, and the
  file-order rule stands: a hand-rolled Python block walker mis-grouped
  the segments (assembled heads like `0021000a` instead of `ffd8ffe0`),
  while the same chunks walked through fmptools' own parser assembled
  cleanly.

The reliable way to walk the blocks is to **link against fmptools and
hook its parser** instead of re-implementing it. A ~150-line C tool
(`fmp2objects`) built as
`cc -O2 -o fmp2objects src/bin/fmp2objects.c -Isrc .libs/libfmptools.a -liconv`
can reuse `process_block`/`process_chunk_chain` (declare the
`process_chunk_chain`/`free_chunk_chain` prototypes yourself -- they are
not in a public header), walk `file->blocks[]` in sector-id order, and
dump every `FMP_CHUNK_DATA_SEGMENT` chunk into `obj/<path>/seg_<idx>`
files plus a `manifest.tsv`. Verify the mapping from dump tokens
('8020', '8021', …) to recovered objects by order and corroborate it
with the image content (EXIF capture time vs. the record's creation
timestamp, which can match to the minute).

For the table dump itself (both `fmp2json` arguments are required: input
file, then output file or `-`; a single argument fails silently), the
Private Use Area characters in dumped text, and keeping the `.fmp12` out of
the published repository, see [the skill](../SKILL.md).

## Marker-anchored scan, segment indices, IEND completion

A simpler recipe recovered **11 of 13** PNG
container pictures byte-identical in one file than the block walk
above -- no fmptools linkage, just a raw scan of the file:

1. Scan the raw bytes for the container **path-push marker**: `38 04`
   immediately followed by `PNGf` (hex `38 04 50 4E 47 66`).
2. From the marker, walk the segment chunks
   (`0x07` / `0x0F`, `segment_index | length (2 bytes BE) | payload`). The
   payload header carries a **global segment index** that increments across
   the whole file; a picture is a run of consecutive indices, so a picture
   **ends where the index stops incrementing**. Concatenate the payloads in
   index order (they may be scattered -- same rule as above).
3. If the last segment of a run is truncated, complete it **backwards** from
   the IEND anchor `49 45 4E 44 AE 42 60 82`: locate the anchor after the
   payload in the file and splice the missing tail onto the reassembled
   stream.

It recovered pictures from 150x208 up to about 2500x3500 pixels. The two
failures are as instructive as the successes:

* one decorative 288x288 placeholder had a **corrupt segment in the source
  file itself** (its IDAT zlib header is invalid) -- no tool can inflate it;
  do not burn time on a corrupt source segment, record the container token
  in a provenance column and ship a UI placeholder instead;
* one record's container was genuinely empty in the original -- keep an empty
  picture, not a placeholder, so the port stays faithful.

The implementation (scan + index run + IEND completion) is about 120 lines of
Python.
