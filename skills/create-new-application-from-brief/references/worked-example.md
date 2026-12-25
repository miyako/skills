# Worked Vertical Slice

This is a real completed challenge application, not a template or a required design. It shows the minimum shape that passed the challenge's compile, runtime and first-window checks.

- Repository: https://github.com/miyako/4d-demo-tool-library-ai
- Runtime status: 4D 21.3 LTS, build 100719
- Screenshots: https://github.com/miyako/4d-demo-tool-library-ai/tree/main/docs/screenshots

## What is in the slice

| Concern | Example |
|---|---|
| Startup entry | [onStartup](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/Project/Sources/DatabaseMethods/onStartup.4dm) calls one application start method |
| Seed + window | [App_Start](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/Project/Sources/Methods/App_Start.4dm) seeds safely, opens the form, sets the window rectangle and calls `DIALOG` |
| First form | [ToolLibrary form method](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/Project/Sources/Forms/ToolLibrary/method.4dm) moves to page 1 on load and loads the Web Area after the event loop starts |
| Compile gate | [COMPILE_Check](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/Project/Sources/Methods/COMPILE_Check.4dm) compiles both targets and writes `compile.json` |
| Acceptance gate | [TEST_Run](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/Project/Sources/Methods/TEST_Run.4dm) writes the acceptance report |
| Runtime evidence | [initial screenshot](https://github.com/miyako/4d-demo-tool-library-ai/blob/main/docs/screenshots/shelf-initial.png) |

The form uses `FORM GOTO PAGE(1; *)` and converts the Web Area file path with `Convert path system to POSIX`. Without those, the application can launch, compile and pass headless tests while the visible first window remains blank.

## What to imitate

- Keep the startup path short: database startup method → application start method → form.
- Seed before the window opens, but make the seed safe to run again.
- Prove a vertical slice before adding more forms: data, one startup method, one usable window.
- Make compile and runtime gates explicit methods so their results can be recorded separately.
- Capture the default first window from the running application, then inspect the screenshot.

## What not to copy

- The tool-library schema, labels and business rules are specific to that brief.
- The exact window rectangle and Web Area layout are presentation choices, not requirements.
- The screenshot is evidence of that run, not proof that a different application renders correctly.

Use this example to understand the shape of a passing slice. Follow the owning 4D skills for the implementation of a new application.
