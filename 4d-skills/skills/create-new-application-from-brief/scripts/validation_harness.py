#!/usr/bin/env python3
"""Run an ordered list of validation gates and keep the command evidence.

The harness is intentionally command-agnostic. Put the exact 4D LSP, compile,
runtime or schema commands for the current project in a JSON spec.

Example::

    python3 validation_harness.py --spec validation.json --out validation

Each gate records its command, exit code, duration and combined output. A gate
passes only when its expected exit code matches and every requested output
pattern is found.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, NoReturn


def error(message: str) -> NoReturn:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(2)


def safe_name(value: str, index: int) -> str:
    cleaned = re.sub(r"[^A-Za-z0-9_.-]+", "-", value.strip()).strip("-")
    return cleaned or f"gate-{index}"


def gate_log_name(out: Path, name: str, index: int) -> Path:
    base = safe_name(name, index)
    candidate = out / f"{base}.log"
    suffix = 1
    while candidate.exists() or candidate.is_symlink():
        candidate = out / f"{base}-{suffix}.log"
        suffix += 1
    return candidate


def parse_expect_exit(gate: dict[str, Any], index: int) -> int:
    value = gate.get("expect_exit", 0)
    if not isinstance(value, int) or isinstance(value, bool):
        error(f"gate {index}: expect_exit must be an integer")
    return value


def validate_gate(gate: Any, index: int, default_timeout: int) -> None:
    if not isinstance(gate, dict):
        error(f"gate {index}: expected an object")
    command = gate.get("cmd")
    if (not isinstance(command, (str, list)) or not command
            or isinstance(command, str) and not command.strip()
            or isinstance(command, list) and any(not isinstance(arg, str) for arg in command)):
        error(f"gate {index}: cmd must be a non-empty string or array of strings")

    parse_expect_exit(gate, index)
    expect_stdout = gate.get("expect_stdout")
    if expect_stdout is not None and not isinstance(expect_stdout, str):
        error(f"gate {index}: expect_stdout must be a regular expression string")
    if expect_stdout is not None:
        try:
            re.compile(expect_stdout)
        except re.error as exc:
            error(f"gate {index}: expect_stdout is not a valid regular expression: {exc}")

    timeout = gate.get("timeout", default_timeout)
    if (not isinstance(timeout, (int, float)) or isinstance(timeout, bool)
            or not math.isfinite(timeout) or timeout <= 0):
        error(f"gate {index}: timeout must be a positive number of seconds")

    cwd = gate.get("cwd")
    if cwd is not None and not isinstance(cwd, str):
        error(f"gate {index}: cwd must be a path string")


def run_gate(
    gate: dict[str, Any],
    index: int,
    out: Path,
    default_timeout: int,
) -> dict[str, Any]:
    name = str(gate.get("name") or f"gate-{index}")
    command = gate["cmd"]
    expected_exit = parse_expect_exit(gate, index)
    expect_stdout = gate.get("expect_stdout")
    timeout = gate.get("timeout", default_timeout)
    cwd = gate.get("cwd")

    started = time.monotonic()
    record: dict[str, Any] = {
        "index": index,
        "name": name,
        "cmd": command,
        "cwd": cwd or ".",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "provider": "subprocess",
    }

    try:
        result = subprocess.run(
            command,
            cwd=cwd,
            shell=isinstance(command, str),
            capture_output=True,
            text=True,
            errors="replace",
            timeout=timeout,
        )
        stdout = result.stdout or ""
        stderr = result.stderr or ""
        output = stdout + ("\n--- stderr ---\n" + stderr if stderr else "")
        record.update(
            exit_code=result.returncode,
            timed_out=False,
            stdout=stdout,
            stderr=stderr,
        )
    except subprocess.TimeoutExpired as exc:
        stdout = exc.stdout or ""
        stderr = exc.stderr or ""
        if isinstance(stdout, bytes):
            stdout = stdout.decode(errors="replace")
        if isinstance(stderr, bytes):
            stderr = stderr.decode(errors="replace")
        output = stdout + ("\n--- stderr ---\n" + stderr if stderr else "")
        record.update(
            exit_code=None,
            timed_out=True,
            stdout=stdout,
            stderr=stderr,
        )
        result = None
    except OSError as exc:
        output = f"could not run command: {exc}\n"
        record.update(exit_code=None, timed_out=False, stdout="", stderr=output)
        result = None

    exit_ok = result is not None and result.returncode == expected_exit
    stdout_ok = True
    if expect_stdout is not None:
        stdout_ok = re.search(expect_stdout, output, flags=re.S) is not None

    passed = exit_ok and stdout_ok
    reasons = []
    if result is None:
        reasons.append("command did not complete")
    elif not exit_ok:
        reasons.append(f"exit code {result.returncode}, expected {expected_exit}")
    if expect_stdout is not None and not stdout_ok:
        reasons.append("expected output pattern was not found")

    record.update(
        expected_exit=expected_exit,
        expect_stdout=expect_stdout,
        passed=passed,
        failure_reason="; ".join(reasons) or None,
        duration_ms=round((time.monotonic() - started) * 1000),
    )

    log_path = gate_log_name(out, name, index)
    try:
        with log_path.open("x", encoding="utf-8") as log:
            log.write(
                f"name: {name}\n"
                f"command: {command!r}\n"
                f"cwd: {record['cwd']}\n"
                f"exit: {record['exit_code']}\n"
                f"duration_ms: {record['duration_ms']}\n"
                f"passed: {passed}\n"
                f"reason: {record['failure_reason']}\n\n"
                f"{output}"
            )
    except OSError as exc:
        error(f"cannot create log {log_path}: {exc}")
    record["log"] = str(log_path)
    record.pop("stdout", None)
    record.pop("stderr", None)

    status = "PASS" if passed else "FAIL"
    print(f"{status} {name} ({record['duration_ms']} ms) -> {log_path}")
    if not passed:
        print(f"     {record['failure_reason']}", file=sys.stderr)
    return record


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", required=True, help="JSON file describing ordered gates")
    parser.add_argument("--out", default="validation", help="Directory for gate logs and report")
    parser.add_argument(
        "--keep-going",
        action="store_true",
        help="Run remaining gates after a failure; the exit status is still non-zero",
    )
    parser.add_argument(
        "--default-timeout",
        type=int,
        default=1800,
        help="Per-gate timeout in seconds when the gate has no timeout (default: 1800)",
    )
    args = parser.parse_args(argv)

    spec_path = Path(args.spec)
    try:
        spec = json.loads(spec_path.read_text(encoding="utf-8"))
    except OSError as exc:
        error(f"cannot read {spec_path}: {exc}")
    except json.JSONDecodeError as exc:
        error(f"{spec_path} is not valid JSON: {exc}")

    gates = spec.get("gates") if isinstance(spec, dict) else None
    if not isinstance(gates, list) or not gates:
        error("spec must contain a non-empty 'gates' array")
    for index, gate in enumerate(gates, 1):
        validate_gate(gate, index, args.default_timeout)

    out = Path(args.out)
    try:
        out.mkdir(parents=True, exist_ok=False)
    except OSError as exc:
        error(f"cannot create fresh output directory {out}: {exc}")
    records = []
    stopped_early = False
    for index, gate in enumerate(gates, 1):
        record = run_gate(gate, index, out, args.default_timeout)
        records.append(record)
        if not record["passed"] and not args.keep_going:
            stopped_early = True
            break

    report = {
        "spec": str(spec_path),
        "recorded": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "stopped_early": stopped_early,
        "all_declared_gates_passed": all(item["passed"] for item in records) and not stopped_early,
        "gates": records,
    }
    report_path = out / "validation-report.json"
    try:
        with report_path.open("x", encoding="utf-8") as report_file:
            report_file.write(json.dumps(report, indent=2) + "\n")
    except OSError as exc:
        error(f"cannot create report {report_path}: {exc}")
    print(f"report: {report_path}")
    return 0 if report["all_declared_gates_passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
