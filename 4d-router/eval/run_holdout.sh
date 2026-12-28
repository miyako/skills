#!/bin/sh
# Full held-out evaluation with the frozen configuration. Resumable: rerun after an interruption.
# Needs LLAMA_SERVER and GGUF_DIR. Run from 4d-router/.
set -u
python3 eval/route_eval.py --set holdout --seeds 1 2 3 --out eval/runs/route-holdout.jsonl > eval/runs/route-holdout.md || echo "route_eval failed"
python3 eval/e2e.py --split holdout --seeds 1 2 --out eval/runs/e2e-holdout.jsonl || echo "e2e failed"
python3 eval/run.py --set holdout --strategies baseline cards det hybrid routed --out eval/runs/holdout.jsonl || echo "run failed"
echo DONE
