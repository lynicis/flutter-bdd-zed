# Flutter BDD for Zed

Standalone Zed extension for Flutter developers practicing A-TDD with
[`bdd_widget_test`](https://pub.dev/packages/bdd_widget_test). It registers the
Gherkin language, syntax-highlights `.feature` files against
[`alistairstead/tree-sitter-gherkin`](https://github.com/alistairstead/tree-sitter-gherkin),
and runs [`flutter-bdd-lsp`](lsp/) — a native Rust language server built in this
repository — for step-level intelligence.

Nothing else needs to be installed: the server binary is downloaded for your
platform on first use.

Using Cucumber? [`zed-extension-cucumber`](https://github.com/thlcodes/zed-extension-cucumber)
covers Gherkin too — the two extensions both register the language, so install
only one of them. See [Related extensions](#related-extensions).

## Features

| Feature                                                | Supported |
| ------------------------------------------------------ | --------- |
| Unresolved-step diagnostics                            | ✅        |
| Go to definition (step → step `.dart` + function line) | ✅        |
| "Create step file" quick-fix (scaffolds the file)      | ✅        |
| Syntax highlighting / outline / indents                | ✅        |
| Document links on steps                                | ❌ Zed has no document-link support ([zed#33587](https://github.com/zed-industries/zed/issues/33587)) — go-to-definition covers it |

The step index is rebuilt whenever a `.feature` file is opened or saved, so step
files created outside the editor are picked up on the next open/save.

## Install

### Dev extension

```sh
cargo build --release --manifest-path lsp/Cargo.toml
```

Then in Zed: `Extensions` → `Install Dev Extension` → select this repository,
and point the server at your build:

```jsonc
{
  "lsp": {
    "flutter-bdd": {
      "binary": { "path": "<repo>/lsp/target/release/flutter-bdd-lsp" }
    }
  }
}
```

Without that override the extension downloads the published binary.

### Registry

Not submitted to the [Zed extension registry](https://github.com/zed-industries/extensions)
yet.

> **Conflict:** this extension registers the **Gherkin** language. Uninstall any
> other extension that also registers it — including
> [`zed-extension-cucumber`](https://github.com/thlcodes/zed-extension-cucumber)
> and the `gherkin` extension — so only one is active.

## Settings

Zed passes `lsp.flutter-bdd.settings` straight to the server. The keys are the
same as the `bdd_widget_test` settings in the VS Code tooling
(`bddWidgetTestHelper.*`):

```jsonc
// ~/.config/zed/settings.json
{
  "lsp": {
    "flutter-bdd": {
      "settings": {
        "stepFolderName": "./step",
        "relativeToTestFolder": true,
        "externalSteps": [],
        "showUnresolvedStepWarnings": true
      }
    }
  }
}
```

`bdd_options.yaml` / `build.yaml` options take precedence over these settings.
Both builder keys are accepted (`bdd_widget_test:` and the documented
`bdd_widget_test|featureBuilder:`), and `package:` external steps are resolved
through `.dart_tool/package_config.json` (honouring `packageUri` and relative
`rootUri` values).

Feature files in any Gherkin dialect work via a `# language: xx` header;
keywords without a trailing space (Chinese, Japanese, Korean) are matched as
written, and `*` is accepted in every dialect.

To use a custom server build instead of the downloaded binary:

```jsonc
{
  "lsp": {
    "flutter-bdd": {
      "binary": { "path": "/path/to/flutter-bdd-lsp" }
    }
  }
}
```

## How it is built

- `lsp/` — `flutter-bdd-lsp`, a standalone Rust crate: JSON-RPC over stdio
  (`lsp-server`), no runtime dependency on Node or on this extension. It parses
  feature files itself, resolves steps against the project's step folders, and
  scaffolds missing step files.
- `src/lib.rs` — the Zed extension shim (WASM) that resolves or downloads the
  server binary and passes the workspace settings through.
- `languages/gherkin/` — language metadata and tree-sitter queries.

```sh
cargo test --manifest-path lsp/Cargo.toml   # unit + stdio end-to-end tests
cargo build                                  # extension shim (host target)
```

## Related extensions

- [`zed-extension-cucumber`](https://github.com/thlcodes/zed-extension-cucumber) —
  Cucumber/Gherkin support backed by `@cucumber/language-server`. It registers
  the same Gherkin language, so install one or the other.
- [`lynicis/flutter-bdd`](https://github.com/lynicis/flutter-bdd) — the
  Flutter `bdd_widget_test` editor tooling (VS Code extension and the original
  Zed extension) whose step naming and resolution rules this server implements.

## Credits

- Grammar: [alistairstead/tree-sitter-gherkin](https://github.com/alistairstead/tree-sitter-gherkin)
  (MIT), a fork of [binhtddev/tree-sitter-gherkin](https://github.com/binhtddev/tree-sitter-gherkin).
- tree-sitter queries adapted from [alameya/zed-gherkin](https://github.com/alameya/zed-gherkin) (MIT).
- Step naming/resolution rules follow the `bdd_widget_test` package
  (`lib/src/**`), verified against its own test fixtures.

## License

MIT
