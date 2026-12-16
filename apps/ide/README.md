# Axiom3D IDE

The Phase 6 desktop and browser IDE foundation. It provides a Three.js viewport,
scene explorer, selection, transform inspector, editable scene JSON, deterministic
local commands, revision history and structural/transform diff.

## Run

~~~sh
cd apps/ide
npm install
npm run dev       # browser preview
npm run tauri dev # native desktop shell (requires Rust and Tauri system dependencies)
~~~

## Blender integration

The native Tauri host embeds the repository's trusted Blender JSONL bridge and
writes it into the application's private AppData directory when connecting. It
starts one persistent background Blender process for the session, rather than
starting a fresh Blender process for every request.

- **Connect Blender** starts the process and negotiates bridge capabilities.
- **Blender Snapshot** reads the current background session's scene.
- **Send Selected** sends the selected cube, sphere or plane as a mesh and applies
  its transform.
- **Disconnect** terminates the background Blender session.

Blender must be installed and available as `blender` on PATH. If it is elsewhere,
set `AXIOM3D_BLENDER_EXECUTABLE` to the executable path before launching the app.
The bridge workspace and generated files are kept under the app's private
AppData directory. Requests use bounded JSONL, request IDs, a 4 MiB line limit
and a 30-second host timeout. The app explicitly maps its Y-up preview coordinates
to Blender's Z-up coordinates for the supported primitive sync path.

The Blender bridge protocol and persistent process round-trip passed in
[Blender runtime run 49705912162](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705912162).
The Tauri desktop build, including the host commands, passed in
[IDE build run 49705532273](https://github.com/MustafaAliraqi/Axiom3D/actions/runs/49705532273).
The UI has not yet been driven end-to-end inside a packaged desktop window.

## Current scope and limits

The viewport currently renders preview primitives, not authoritative Axiom geometry
assets. The local Run command accepts deterministic offline commands: add
cube/sphere/plane NAME, move NAME X Y Z, and delete NAME. The separate Ask Agent
button calls the Rust agent runtime through a configurable OpenAI-compatible
Chat Completions provider. This is a protocol adapter, not an official vendor SDK
or a claim of support for every provider-specific API.

The Blender sync path currently sends one selected primitive into the background
Blender session. It does not yet import arbitrary Blender projects, synchronize
materials/animation/rigs, support CAD/B-Rep, or provide bidirectional live scene
synchronization.

In desktop mode, Save Project and Load persist the current scene JSON under the
application's private AppData projects directory; filenames are restricted to a
single .axiom.json file name. Browser preview falls back to downloading JSON when
native storage is unavailable.

The model provider reads configuration from the desktop process environment; the API key is never placed in React state, browser storage, scene files or logs.

~~~sh
export AXIOM3D_API_KEY="your-api-key"
export AXIOM3D_MODEL="your-model-id"
# Optional; defaults to https://api.openai.com/v1
export AXIOM3D_API_BASE_URL="https://api.openai.com/v1"
npm run tauri dev
~~~

On Windows PowerShell, set the same variables with $env:AXIOM3D_API_KEY, $env:AXIOM3D_MODEL and $env:AXIOM3D_API_BASE_URL before launching. Local OpenAI-compatible endpoints may use HTTP only on loopback (for example 127.0.0.1); remote endpoints must use HTTPS.

The initial agent tool allow-list is deliberately limited to scene.inspect, scene.add_primitive and scene.move_primitive. It cannot delete nodes, run scripts, access arbitrary files, or invoke Blender. To send a selected preview primitive to Blender, use Send Selected explicitly. The provider and host tests are being run in CI before this integration is marked verified.

Script source is editable/exportable but never executed by the UI. Full geometry asset rendering, transaction-backed undo, multi-file project/assets, broader model-provider protocols, model-driven Blender tools, and complete multi-application scene synchronization remain future integration work.
