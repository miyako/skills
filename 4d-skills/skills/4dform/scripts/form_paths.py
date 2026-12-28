"""Resolve form directories for the form validation helpers."""
import os


def form_directories(roots):
    directories = []
    for root in roots:
        if not os.path.isdir(root):
            raise ValueError(f"form path is not a directory: {root}")
        if os.path.isfile(os.path.join(root, "form.4DForm")):
            found = [root]
        else:
            found = [os.path.join(root, name) for name in sorted(os.listdir(root))
                     if os.path.isfile(os.path.join(root, name, "form.4DForm"))]
        if not found:
            raise ValueError(f"no form.4DForm found under: {root}")
        directories.extend(found)
    return directories
