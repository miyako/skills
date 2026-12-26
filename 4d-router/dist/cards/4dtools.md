## 4dtools
Download and provision the platform-specific command-line tools required by the 4D development skills. Use when a required tool is not available locally, or when the skillset needs to initialize its bundled tools.
Rules (extracted):
- Downloaded tools must be placed under the `tools/` directory at the root of the repository being worked on (the repo that contains the 4D project), not inside the skills repository itself.
- Do not install them globally and do not modify the user's PATH.
- Do not assume that the operating system alone identifies the correct asset.
- The [historical Unix recipe](references/historical-recipes.md#macos-and-linux) illustrates asset naming only and must not be executed as written.
- The [historical Windows recipe](references/historical-recipes.md#windows-powershell) illustrates asset naming only and must not be executed as written.
- Apply the installation safety gate to each required tool. Do not batch-download tools that are not needed by the current operation.
- Do not overwrite a working bundled executable unnecessarily.
- do not download a different architecture;
More: read_section("4dtools", id). Sections: purpose, installation-location, fixerupper-provisioning, safe-data-reader-exports, platform-detection, download-and-install-procedure, provisioning-multiple-tools, verification, existing-tools, failure-handling, security, use-by-other-skills. Reference files: references/historical-recipes.md, references/tool-catalog.md, references/tool-provisioning.md, references/tool-verification.md
