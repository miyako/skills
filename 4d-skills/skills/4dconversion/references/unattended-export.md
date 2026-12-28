# Unattended export with a temporary component

When opening the binary succeeds, copied-data use is separately authorized,
and GUI automation is unavailable, PR #246 reports an isolated full 4D
21.3 LTS run that invoked the exporter through a shared component method.
This avoids interacting with the Design interface; it does not bypass
conversion errors or prove that tool4d supports this route. One tested
database produced a project and log with `success:false`, so inspect the
result rather than treating component execution as a successful conversion.

1. Make a separate complete working copy and put an authorized compatible
   copied `.4DD` inside its `.4dbase`. Verify no other process has that structure or data
   open. Choose fresh destination and result paths **outside** the package;
   their parent directories must already exist. Choose a fresh run-record path
   outside the package, separate from both output paths.
2. With Python 3.9 or later, run the bundled helper. Set `SKILL_DIR` to this
   skill's directory and substitute the absolute paths:

   ```sh
   ( set -C; python3 "$SKILL_DIR/scripts/export_component.py" \
     --full-4d "$FULL_4D" \
     --working-structure "$WORKING_DB" \
     --copied-data "$COPIED_DATA" \
     --destination "$EXPORT_DESTINATION" \
     --result "$EXPORT_RESULT_JSON" \
     --confirm-isolated-copy > "$RUN_RECORD_JSON" )
   ```

   The helper creates `Components/ConversionExport.4dbase` in the working
   copy, including its project, catalog, settings, shared-method metadata and
   startup method. It refuses to overwrite an existing component, destination
   or result. It invokes only the specified full 4D process and leaves the
   component in place for inspection. `--confirm-isolated-copy` confirms the
   operator's preflight; it does not detect locks or prove the data matches.
   The default timeout is 180 seconds; `--timeout` overrides it. On timeout
   the helper terminates only the process it started. Paths containing quotes,
   backslashes or line breaks are rejected.
3. Keep the run record, exporter result, complete log and generated files.
   Exit 0 requires process exit 0, `success:true` and a generated project;
   exit 1 includes timeouts, missing results and reported export failures.
   Inspect the result and all diagnostics even on exit 0 and apply the same
   behavioral-verification gates as an interactive export. A missing result
   means invocation or completion was not established. Do not repeatedly retry
   a deterministic exporter error.
