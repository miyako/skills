---
object: "form"
json_type: null
keywords: ["print", "printer", "markers", "PDF", "printable area"]
summary: "Printer form markers, events, plug-in areas and printable bounds."
---

# Printer Forms

### Markers (print areas)

`markerHeader`, `markerBody`, `markerFooter` and `markerBreak` are optional
integer properties at the form root (pixel offsets from the top; the schema
also accepts arrays of offsets for repeated markers). They define the
header/detail/footer areas that the print engine and list display use.

**A `detailPrinter` form without markers produced blank pages in the
observed tests.** Its detail area had zero height when no `markerBody` was
declared: `Print form([Table]; "Form")` then returns 0, and both
`PRINT SELECTION` and the bundled `print_form_to_file` asset emit pages whose
content stream is just `q Q` -- valid page geometry (`MediaBox`, page count,
fonts referenced) with nothing drawn, and no error anywhere. Declaring
`"markerHeader": 0, "markerBody": <detail height>` fixes it (measured on
21.2 LTS build 21.100691: the same form went from an 889-byte blank PDF to a
76 KB report; reproduced identically on 21 R5 build 100233). This silently-blank failure mode is easy to misdiagnose as a
broken host print layer -- check the form's markers before blaming the
environment, and verify printed output by rendering it, not by file size.

**`Print form` events and area selector.** `Print form` generates only the
`On Printing Detail` event in the form method, and the `formData` object is
available there ([Print form](https://developer.4d.com/docs/commands/print-form)).
A printer form whose method fills its variables in `On Load` prints them
empty with no error: enable `onPrintingDetail` in the form's `events` and
test `FORM Event.code=On Printing Detail`. With three parameters the third
is a print-marker constant (`Form detail` = 0, `Form header` = 200,
`Form footer` = 100, `Form break0`.. = 300..) -- not a mode flag -- and with
four, `areaStart`/`areaEnd` in pixels. The function returns the height of
the printed section, but do not use it as a success gate: a blank no-marker
form returns 0, and so did a complete, data-bearing PDF on 21 R5 tool4d
(100233). Verify the PDF itself.

**Plug-in areas on printed forms.** Measured on 21.3 LTS (100719), macOS:

- Printing creates a separate instance of the area. It does not show the
  document of the area on screen: fill it in `On Printing Detail`.
- The area is printed at its size in the form and the rest is cut, with
  `Print form` and with `PRINT RECORD`, even when the plug-in asks 4D for more
  height. Make the object high enough for its content.
- On Windows a plug-in area can print blank with the default printing layer
  ([4D knowledge base](https://kb.4d.com/assetid=78818)). For an affected
  setup, evaluate `SET PRINT OPTION(Legacy printing layer option; 1)`
  before `OPEN PRINTING JOB` and verify the resulting output.

**But keep the form shorter than the paper.** The print engine does not print
into the full `MediaBox`: it offsets the form from the page top (measured
~18 pt on the same build, macOS PDF destination) and breaks pages at the
printable boundary near the bottom. A form sized to the full A4 height
(842 pt) with `markerBody: 842` therefore pushed its bottom-most object onto
a spill page and appended a blank trailing page to *every* record -- 6
records printed as 13 pages, 6 of them blank, with no error. Resizing the
form to 760 pt (`markerBody: 760`, bottom object ~80 pt above the page
bottom) printed the same data as 7 pages with the footer rule on page 1.
Size a one-record-per-page printer form to fit inside the printable area,
not the paper, and count the output pages: unexpected extra pages warrant
investigation.

That overflow is a measured risk, not a universal rule for every 4D/print
path. In ApiaryOS on 4D 21.3 LTS (100719), three `detailPrinter` A4 forms
declared `markerBody: 842` and placed a footer at top 790, yet each exported
as exactly one 595-by-842-point PDF with the bottom text present. The trial
used `Print form` in a fresh `tool4d` process for each document (commit
`231ccabc033cad656a60d86e3fba1de48f5c334c`, forms under
`Project/Sources/Forms/` and PDFs under
`Project/Documentation/Samples/`). This counterexample does not remove the
21.2 LTS spill-page failure above. Keep forms comfortably inside the imageable
area when possible, and verify the target build with page count, extracted
text and a rendered-page inspection rather than assuming a full-height form
always passes or always fails.

**The horizontal margins clip too.** In that observed setup, 18 pt margins
applied on the left and right: with `PRINT FORM` the whole form was shifted by the margins
and clipped to the printable window, so a form sized to the full A4 width
(595 pt) only prints inside x ∈ [18, 577] -- the PDF page is still 595 pt
wide, but a clip rectangle `18 … 577 … W n` in the content stream cuts
everything beyond, with no error. A QR box at x 480-600 "printed" as a
QR truncated on the right even though the embedded image was complete
(verified by decoding the image out of the PDF); the visible page render
would not scan. In that case the right-edge boundary was x ≤ 577; measure
the printable area for the actual paper, printer and platform. Confirm by
decoding/scanning the *rendered* page -- an intact embedded image says
nothing about what the print clip leaves visible.

