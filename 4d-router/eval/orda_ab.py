"""Compare two 4dorda cards on orda_tasks.py. Both arms also get the 4dlang card, as the router serves it.

    python3 4d-router/eval/orda_ab.py --old <checkout with generated dist> --out runs/orda-ab.jsonl --models gpt-oss-20b
"""
import argparse, json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import host, llama
import orda_tasks as A

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--old", required=True)
p.add_argument("--out", required=True)
p.add_argument("--models", nargs="+", required=True)
o = p.parse_args()
card = lambda root, n: (Path(root) / "4d-router/dist/cards" / (n + ".md")).read_text()
arms = {arm: card(root, "4dlang") + "\n" + card(root, "4dorda") for arm, root in (("old", o.old), ("new", HERE.parent.parent))}
for m in o.models:
    extra=("-ctk","q8_0","-ctv","q8_0") if m=="qwen3-coder-30b" else ()
    with llama.Server(m, HERE / "runs", extra), ThreadPoolExecutor(1) as ex:
        fut=[]
        for arm,c in arms.items():
            for t in A.TASKS:
                r=llama.chat([{"role":"system","content":"You are a 4D developer. Use these notes.\n\n"+c},{"role":"user","content":A.SCHEMA+"\n"+t[2]+A.ASK}],temperature=0,seed=1,max_tokens=4000,**host.FAST.get(m,{}))
                a=r["choices"][0]["message"].get("content") or ""; fut.append((arm,t,a,r["usage"],ex.submit(A.grade,t,a)))
        with open(o.out, "a") as fh:
            for arm,t,a,u,f in fut:
                ok,d=f.result(); fh.write(json.dumps(dict(model=m,arm=arm,task=t[0],track=t[1],ok=ok,detail=d,usage=u,answer=a),ensure_ascii=False)+"\n")
    print(m,"done",flush=True)
