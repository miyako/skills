"""Resolve form directories and files for the form validation helpers."""
import os


def _directory_forms(root):
    if os.path.isfile(os.path.join(root, "form.4DForm")):
        return [root]
    found = [os.path.join(root, name) for name in sorted(os.listdir(root))
             if os.path.isfile(os.path.join(root, name, "form.4DForm"))]
    if not found:
        raise ValueError(f"no form.4DForm found under: {root}")
    return found


def form_directories(roots):
    directories = []
    for root in roots:
        root = os.fspath(root)
        if os.path.isfile(root):
            if os.path.basename(root) != "form.4DForm":
                raise ValueError(f"not a form.4DForm file: {root}")
            directories.append(os.path.dirname(root) or ".")
        elif os.path.isdir(root):
            directories.extend(_directory_forms(root))
        elif not os.path.exists(root):
            raise ValueError(f"form path does not exist: {root}")
        else:
            raise ValueError(f"form path is not a file or directory: {root}")
    return directories


def form_files(roots):
    files = []
    for root in roots:
        root = os.fspath(root)
        if os.path.isfile(root):
            if not root.endswith(".4DForm"):
                raise ValueError(f"not a .4DForm file: {root}")
            files.append(root)
        elif os.path.isdir(root):
            files.extend(os.path.join(d, "form.4DForm") for d in _directory_forms(root))
        elif not os.path.exists(root):
            raise ValueError(f"form path does not exist: {root}")
        else:
            raise ValueError(f"form path is not a file or directory: {root}")
    return files
