## demo-feature-comparison
Build a 4D demo that compares an old technique with a new release's feature (for example rectangles behind borderless inputs vs 21 R5 padding, verticalAlign and borderRadius on the input itself): one shared form …
Rules (extracted):
- The audience must see that the **only** difference is the technique. The running example is one form built twice: once with the 21 R4 technique (rectangles behind borderless text and inputs) and once with the 21 R5 properties (`padding*`, `verticalAlign`, `borderRadius`, `fill` on the objects). The names are examples.
- Use an available deadline controller (e.g. 90 s), and stop only processes started and owned by this task. Do not assume GNU `timeout` is installed.
- Capture from a scratch copy of the project, so harness methods never enter the shipped demo.
More: read_section("demo-feature-comparison", id). Sections: related, structure, version, geometry, captures, checklist
