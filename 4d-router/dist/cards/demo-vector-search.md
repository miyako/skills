## demo-vector-search
Build and present a 4D vector-search demo: realistic corpus scale, a real vector index (not a B-tree on a vector field), headless data build in batches, per-model threshold calibration on the real corpus, timing indexed vs full-scan queries side by side, a brute-force sanity check, and README numbers. Use when creating, fixing or presenting a demo of 4D.Vector fields, vector indexes or semantic search.
Rules (extracted):
- Check the catalog: the indexed field must carry a vector index (`type="20"`), on a table that is not in the trash (`4dcatalog`). An inherited demo had `type="3"` on both fields, so it compared two scans.
- Build only with authorized, disposable data. Before changing an existing project or data file, preserve verified independent backups outside disposable worktrees and work on isolated copies; do not drop an index from user data.
More: read_section("demo-vector-search", id). Sections: related, data, build-headless, calibrate-the-threshold, sanity-check, present, checklist
