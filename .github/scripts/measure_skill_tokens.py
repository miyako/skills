#!/usr/bin/env python3
"""Measure files using a locally installed Hugging Face tokenizer, without downloads."""
import argparse
import hashlib
import json
import sys
from pathlib import Path


def tokenizer_files(directory, tokenizer):
    """Hash recognized local tokenizer inputs, not model weight files."""
    names = {
        "config.json", "tokenizer_config.json", "tokenizer.json",
        "special_tokens_map.json", "added_tokens.json", "chat_template.jinja",
    }
    vocab_names = getattr(tokenizer, "vocab_files_names", None)
    if isinstance(vocab_names, dict):
        names.update(name for name in vocab_names.values()
                     if isinstance(name, str) and Path(name).name == name)
    result = []
    for name in sorted(names):
        path = directory / name
        if path.is_file():
            digest = hashlib.sha256()
            size = 0
            with path.open("rb") as source:
                for block in iter(lambda: source.read(1024 * 1024), b""):
                    digest.update(block)
                    size += len(block)
            result.append({"path": name, "bytes": size, "sha256": digest.hexdigest()})
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tokenizer", type=Path, required=True,
                        help="local tokenizer directory; remote model IDs are not accepted")
    parser.add_argument("--model", required=True, help="model identifier supplied by operator")
    parser.add_argument("--tokenizer-id", required=True, help="tokenizer identifier supplied by operator")
    parser.add_argument("--revision", required=True, help="tokenizer revision supplied by operator")
    parser.add_argument("--special-tokens", choices=("include", "exclude"), required=True)
    parser.add_argument("--separator",
                        help="join input files in order with this exact text and measure the result")
    parser.add_argument("--knowledge-budget", type=int,
                        help="maximum tokens in the joined knowledge payload; requires --separator")
    parser.add_argument("files", nargs="+", type=Path)
    args = parser.parse_args()
    if args.knowledge_budget is not None:
        if args.knowledge_budget < 0:
            parser.error("--knowledge-budget must be non-negative")
        if args.separator is None:
            parser.error("--knowledge-budget requires --separator")
    if not args.tokenizer.is_dir():
        parser.error("--tokenizer must be an existing local directory")
    try:
        import transformers
        from transformers import AutoTokenizer
    except ImportError:
        sys.exit("transformers is not installed; no exact token count was measured")
    try:
        tokenizer = AutoTokenizer.from_pretrained(
            str(args.tokenizer.resolve()), local_files_only=True, trust_remote_code=False)
    except (OSError, ValueError, ImportError) as error:
        sys.exit(f"cannot load local tokenizer; no exact token count was measured: {error}")
    files = []
    texts = []
    for path in args.files:
        data = path.read_bytes()
        text = data.decode("utf-8")
        texts.append(text)
        files.append({"path": str(path), "sha256": hashlib.sha256(data).hexdigest(),
                      "tokens": len(tokenizer.encode(
                          text, add_special_tokens=args.special_tokens == "include"))})
    result = {
        "model_claimed": args.model, "tokenizer_id_claimed": args.tokenizer_id,
        "tokenizer_directory": str(args.tokenizer.resolve()),
        "revision_claimed": args.revision, "revision_verified": False,
        "implementation": type(tokenizer).__name__,
        "transformers_version": transformers.__version__,
        "tokenizer_files": tokenizer_files(args.tokenizer, tokenizer),
        "tokenizer_files_scope": "Recognized local tokenizer files; other inputs may exist.",
        "special_tokens": args.special_tokens, "files": files,
        "note": "Counts do not include the surrounding prompt, tools or chat template.",
    }
    if args.separator is not None:
        joined = args.separator.join(texts)
        count = len(tokenizer.encode(
            joined, add_special_tokens=args.special_tokens == "include"))
        result["joined"] = {
            "separator": args.separator,
            "sha256": hashlib.sha256(joined.encode("utf-8")).hexdigest(),
            "tokens": count,
        }
        if args.knowledge_budget is not None:
            result["joined"]["knowledge_budget"] = args.knowledge_budget
            result["joined"]["within_budget"] = count <= args.knowledge_budget
    print(json.dumps(result, indent=2))
    return int(args.knowledge_budget is not None
               and not result["joined"]["within_budget"])


if __name__ == "__main__":
    raise SystemExit(main())
