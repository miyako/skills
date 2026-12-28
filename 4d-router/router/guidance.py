"""The one host-side decision: which cards to inject for a request."""
import host as H


def select(h, model, task, files=(), seed=1, strategy="routed"):
    """{'skills', 'block', 'route'}; `block` is the exact text that will consume context."""
    system, _tools, picked, route = h.setup(strategy, model, task, list(files), seed)
    block = system[len(H.PREAMBLE):].strip()
    return {"skills": picked, "block": block, "route": route}
