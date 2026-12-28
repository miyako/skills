## technote-localise-screenshots
Mechanically localise screenshot text using authoritative 4D or demo XLIFF strings and context-correct fonts, preserving nontext pixels. Distinguish 4D UI, demo UI, browser content/chrome and native OS dialogs; use full GUI 4D capture when rendering is uncertain. Use for screenshot figures, not diagram overlays.
Rules (extracted):
- This skill owns screenshot text replacement and its evidence. Use existing image/text tools and small task-specific scripts, not a new imaging framework. Do not use generative image recreation, inpainting, or a generic diagram overlay to approximate application UI.
- Do not copy app bundles, bulk resource dumps or proprietary fonts into the consumer repository or this skill. Keep only the minimal task mapping and resource provenance needed to reproduce the selected labels.
- Match the demo version and approved data state. Do not translate code, object names, record values or placeholders merely because OCR found them. Do not modify demo `.4dm` files, forms or startup behaviour just to obtain a capture without approval.
- Keep `figures/fig-NN.png` byte-for-byte unchanged. Work from it each time; never iteratively edit a previous translated raster.
More: read_section("technote-localise-screenshots", id). Sections: related-skills, 1-inventory-and-agree-the-scope-checkpoint, 2-resolve-authoritative-strings-before-drawing, 3-establish-fonts-and-geometry-checkpoint, 4-replace-text-mechanically, 5-verify-uncertain-rendering-with-actual-ui, 6-review-and-repeatability-gate
