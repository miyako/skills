# Token incidents

Load this reference when investigating an incorrect token mapping or a
tokenized parsing failure. For the rules for writing and verifying tokens,
use `../SKILL.md` first; these observations are not a token lookup table.

## Incorrect mappings

A confidently remembered token is as dangerous as a random one:

- `Size of array:C267` was written from memory, but `C267` is another command.
- A later session invented `Not:C34`, `Movable form dialog box:K39:8`, and
  `On Data Change:K2:15`.
- Another invented `File:C477`, which resolved as "Get text resource", and
  `Folder:C482`, which resolved as "SET DOCUMENT POSITION". It also wrote an
  event constant in a nonexistent `K4` namespace, `On Clicked:K4:1`.
- `New collection:C1781` resolved to a Text-returning command, leaving a
  typed variable Null. The failure surfaced later as `Undefined collection`
  on the first `.push()` in a form's `On Load`, preventing the demo window
  from finishing loading.
- `New collection:C1487` was caught only when the interpreted runtime
  aborted the form's `On Load` with a syntax error.

Both `New collection` inventions passed `4dlsp` / `tool4d-lsp-stdio validate`
with zero diagnostics; only running the code exposed them.

## Parsing observation

Under `tokenizedText: false`, a bare (paren-less) `New collection:C1781`
raised `[59] 4D was expecting an expression` in isolation, while the
constant token `True:C214` and `Form:C1466` in expression position parsed
successfully. A clean run of other tokenized lines does not establish that
the suspect line is valid.
