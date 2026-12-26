"""Minimal llama-server lifecycle and HTTP client (stdlib only)."""
import json, os, subprocess, time, urllib.request, urllib.error, signal, sys, threading
from pathlib import Path

SERVER = os.environ.get("LLAMA_SERVER", "llama-server")
GGUF = Path(os.environ.get("GGUF_DIR", Path.home() / "Desktop/GGUF"))
PORT = int(os.environ.get("LLAMA_PORT", "8931"))
CTX = 32768
MODELS = {
    "qwen4-35b": "1. Qwen4-35B-A3B/Qwen4-35B-A3B-IQ3_XXS-00001-of-00002.gguf",
    "qwen3.6-35b": "2. Qwen3.6-35B-A3B/Qwen_Qwen3.6-35B-A3B-IQ3_M.gguf",
    "gemma4-26b": "3. Gemma4-26B-A4B/gemma-4-26B-A4B-it-qat-UD-Q4_K_XL.gguf",
    "qwen3-coder-30b": "4. Qwen3 Coder-30B-A3B/Qwen3-Coder-30B-A3B-Instruct-IQ4_XS.gguf",
    "lfm2.5-24b": "5. LFM2.5-24B-A2B/LFM2.5-24B-A2B-Q4_K_M.gguf",
    "gpt-oss-20b": "6. GPT-OSS-20B-A3B/gpt-oss-20b-MXFP4.gguf",
}


def url(path):
    return f"http://127.0.0.1:{PORT}{path}"


def request(path, body=None, timeout=900):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url(path), data=data, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        raise RuntimeError(f"HTTP {e.code} {path}: {e.read().decode('utf-8', 'replace')[:2000]}") from None


class Server:
    def __init__(self, model, log_dir, extra=()):
        self.model, self.extra = model, list(extra)
        self.args = [SERVER, "-m", str(GGUF / MODELS[model]), "-c", str(CTX), "-np", "1",
                     "--host", "127.0.0.1", "--port", str(PORT), "--jinja", *self.extra]
        self.log = Path(log_dir) / f"server-{model}.log"

    def __enter__(self):
        try:
            request("/health", timeout=2)
        except Exception:
            pass
        else:
            raise RuntimeError(f"port {PORT} already serves something; refusing to interfere")
        # A plain kill must still run __exit__, otherwise the server we started is orphaned.
        if threading.current_thread() is threading.main_thread():
            signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
        self.log.parent.mkdir(parents=True, exist_ok=True)
        self._fh = open(self.log, "w")
        self.proc = subprocess.Popen(self.args, stdout=self._fh, stderr=subprocess.STDOUT)
        start = time.time()
        while True:
            if self.proc.poll() is not None:
                raise RuntimeError(f"{self.model}: server exited {self.proc.returncode}; see {self.log}")
            try:
                if request("/health", timeout=2).get("status") == "ok":
                    break
            except Exception:
                pass
            if time.time() - start > 900:
                self.__exit__()
                raise RuntimeError(f"{self.model}: not ready after 900s")
            time.sleep(1)
        self.load_seconds = round(time.time() - start, 1)
        return self

    def __exit__(self, *exc):
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(60)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        self._fh.close()


def count_tokens(text):
    return len(request("/tokenize", {"content": text, "add_special": False})["tokens"])


def chat(messages, tools=None, **kw):
    body = {"messages": messages, "cache_prompt": True, **kw}
    if tools:
        body["tools"] = tools
    return request("/v1/chat/completions", body)


def prompt_tokens(messages, tools=None, **kw):
    """Tokens of the fully templated prompt, as the model's own template renders it."""
    body = {"messages": messages, **kw}
    if tools:
        body["tools"] = tools
    return count_tokens(request("/apply-template", body)["prompt"])
