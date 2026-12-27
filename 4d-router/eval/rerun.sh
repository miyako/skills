#!/bin/sh
# Repeats what the first held-out pass got wrong through harness defects (see RESULTS.md).
python3 eval/e2e.py --split holdout --seeds 1 2 --out eval/runs/e2e-holdout.jsonl
python3 eval/run.py --set holdout --strategies baseline cards det hybrid routed --out eval/runs/holdout.jsonl
echo DONE
