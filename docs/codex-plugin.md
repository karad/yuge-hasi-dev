# Optional Codex Plugin

The command below targets the v0.2.0 release. Use it once that tag is public;
a local version change does not publish a marketplace tag.

Install the CLI first, then add the release marketplace and select **Install**
for **Yuge Hasi Devkit** in the Codex Plugins screen:

```sh
codex plugin marketplace add karad/yuge-hasi-dev --ref v0.2.0 --sparse .agents/plugins
```

The plugin guides pairing, validation, and deployment only when those actions
are requested. It does not include an MCP server or external service.

For direct CLI use, follow the [installation walkthrough](../README.md#install-your-game).
