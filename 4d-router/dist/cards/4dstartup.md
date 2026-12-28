## 4dstartup
Open and sequence 4D form windows from startup methods, menus, or other forms. Covers the documented blocking and non-blocking DIALOG patterns, form data, window creation, and standard accept/cancel behavior.
Rules (extracted):
- Pass `*` to return from `DIALOG` while leaving the form open. A window must exist before the call. The form closes when the user accepts or cancels; 4D closes the window automatically for this syntax.
- Do not add `CLOSE WINDOW` after this non-blocking call unless the application intentionally closes the window through a separate action.
- For class-backed forms, either omit form data or pass an instance of the form's class. Do not pass an unrelated object when the form expects class methods or properties.
More: read_section("4dstartup", id). Sections: scope, open-a-blocking-dialog, open-a-non-blocking-dialog, pass-data-to-a-form, accept-and-cancel, checklist
