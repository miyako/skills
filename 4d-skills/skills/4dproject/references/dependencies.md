# Declaring 4D Component Dependencies

Use this reference when a project consumes a 4D component. For publishing
and versioning a component, see `component-releases.md`.

4D documents component dependencies in
[`Project/Sources/dependencies.json`](https://developer.4d.com/docs/21/Project/components).
The file declares component names and, for GitHub-hosted components, the
repository and release selector:

```json
{
  "dependencies": {
    "exampleComponent": {
      "github": "owner/exampleComponent",
      "version": "1.2.3"
    }
  }
}
```

The official documentation describes both `tag` and `version` selectors.
Use an exact release identifier when reproducible builds are required.
It also documents version ranges; avoid floating selectors when the
project must keep using the same dependency until deliberately updated.

## Local and GitHub Components

4D supports local components and GitHub-hosted components. A local
component can be installed in the project's `Components/` folder or
declared through `dependencies.json` and, where needed,
`environment4d.json`. GitHub dependencies are declared with an owner and
repository. The repository release must include a ZIP named after the
repository, as described in the official documentation.

If the same component is installed in multiple locations, 4D's priority
order is: the project `Components/` folder, dependencies declared in
`dependencies.json` (with the `environment4d.json` path overriding the
declared path), then internal user components. See [the documented
priority order](https://developer.4d.com/docs/21/Project/components#priority).

Components may be interpreted or compiled. 4D documents that interpreted
projects can use either type, while compiled projects require compiled
components. Keep the component package format compatible with the host's
execution mode.

## Headless Validation

Before using tool4d or its LSP on a project with dependencies, use
[4dcomponents](../../4dcomponents/SKILL.md) to resolve and stage them.
The experimental CLI does not replace the full 4D Dependency manager.

Do not infer component discovery, dependency installation, or compilation
behavior in a headless tool from the 4D IDE documentation. Validate with
the exact tool and 4D version used by the project:

1. Confirm the intended dependency version or tag.
2. Verify that the component class resolves in the host project.
3. Exercise a real component call and check its result.
4. Test interpreted and compiled execution separately when both are
   required.

Record a minimal reproducer and the exact 4D/tool build before describing
an observed limitation as general behavior. Do not copy component source
or binaries into version control when the dependency configuration
already provides them.

References:
- 4D Dependencies: https://developer.4d.com/docs/21/Project/components
- 4D project architecture: https://developer.4d.com/docs/21/Project/architecture
