# Axiom3D IDE frontend

A browser-based IDE foundation for the Phase 6 workflow. It provides a synchronized
scene explorer, Three.js viewport selection, transform inspector, editable scene
JSON, deterministic local command console, revision history and structural/
transform diff.

## Run

~~~sh
cd apps/ide
npm install
npm run dev       # browser preview
npm run tauri dev # native desktop shell (requires Rust and Tauri system dependencies)
~~~

## Current scope and limits

The viewport currently renders preview primitives (cube, sphere and plane), not
authoritative geometry assets. The console accepts deterministic local commands:
add cube/sphere/plane NAME, move NAME X Y Z, and delete NAME. It is not an LLM
agent and does not call the Rust agent runtime. Scene JSON editing, selection
synchronization, transform editing, export and history restoration are functional
within the browser session.

A Tauri 2 native desktop shell is included. In desktop mode, Save Project and Load
persist the current scene JSON under the application's private AppData projects
directory; filenames are restricted to a single .axiom.json file name. Browser
preview falls back to downloading JSON when native storage is unavailable.

The UI is not yet connected to a model provider or the Rust agent runtime, and it
does not launch the Blender bridge. Script source is editable/exportable but never
executed by the UI. Full geometry asset rendering, transaction-backed undo,
multi-file project/assets, and live application IPC remain future integration work.
The Linux desktop build is under CI verification; Windows/macOS release bundles
are defined in the tagged release workflow but are not yet produced.
