# Project Dashboard

The launcher for the Cocos-style editor, like Cocos Dashboard but without sign-in:

- **Projects**: list, search, create from templates (`data/templates.json`), add existing
  folders, choose the **engine version per project**, open (button or double-click), show in
  folder, remove from the list.
- **Engines**: installed Cocos Creator versions (built-in engines, found automatically), custom
  engine folders (add, or create one by copying a version), the default engine for new projects,
  and the **editor program** to start. **Get / update engine (git main)** clones or fast-forwards
  `PhuNope/cc-engine-custom` in a background worker into `config_dir()/editors/engine-main`,
  then registers it. Requires Git on PATH; does not install npm dependencies or compile the engine.

The editor only opens projects through the Dashboard:
`cocos_editor_rs --project <folder> --engine <folder> --from-dashboard` (the contract in
`cocos-shared/src/contract.rs` in the editor repository).

Build needs the editor repository cloned beside this one as `app` (the shared crate is
`../app/cocos-shared`); see `docs/REPOS.md`. The list is saved in `%APPDATA%/cocos-editor-rs/dashboard.json`.

```sh
cargo run                                 # the Dashboard
cargo run -- --screenshot shots/dash.png  # draw, save a picture, exit
cargo test                                # DashboardService use cases with fake adapters
node tools/make-templates.js <editor repo>   # rebuild data/templates.json from the editor's sample project
```

Finding the editor: the path typed in Engines → Editor program, else `cocos_editor_rs` beside the
Dashboard, else a sibling checkout `../app/target/{release,debug}/`.

Code: `model` (data) ← `service` (use cases through `ports`) ← `infra` (JSON file, engine
discovery via cocos-shared, templates, starting the editor) and `ui` (egui). See `AGENTS.md`.

### Dashboard updates

On normal startup, Dashboard checks its own latest stable GitHub Release in a background worker (curl required). A newer numeric stable tag opens a prompt with release notes. Update opens the official release page for manual download/replacement; Later dismisses for this run. Check for updates is available in the sidebar. No release or offline errors do not block project work. Automatic verified binary replacement is planned separately (D6.2). Screenshot mode skips the check.

### Verification

See [CI and toolchain](docs/CI_AND_TOOLCHAIN.md) for the pinned sibling checkout and non-release Windows MSVC/Linux X11 verification workflow. CI status must be checked before claiming build support.

## GD17 project workflow
Projects has All / Recent / Favorites, persisted Pin and per-project Health.
An unavailable assigned engine must be replaced explicitly; the Dashboard
never silently launches a different engine. Health is a bounded read-only
structural project/engine check, not runtime qualification. Windows Dashboard
CI builds and uploads the exact pinned shared-crate preview executable.
