# Axiom3D IDE frontend

A browser-based IDE foundation for the Phase 6 workflow. It provides a synchronized
scene explorer, Three.js viewport selection, transform inspector, editable scene
JSON, deterministic local command console, revision history and structural/
transform diff.

## Run

~~~sh
cd apps/ide
npm install
npm run dev
~~~

## Current scope and limits

The viewport currently renders preview primitives (cube, sphere and plane), not
authoritative geometry assets. The console accepts deterministic local commands:
add cube/sphere/plane NAME, move NAME X Y Z, and delete NAME. It is not an LLM
agent and does not call the Rust agent runtime. Scene JSON editing, selection
synchronization, transform editing, export and history restoration are functional
within the browser session.

This frontend is not yet a native desktop shell. Persistent project storage,
real Rust/Blender host IPC, undo transaction integration, full geometry rendering,
and provider-backed chat remain integration work beyond this UI foundation.
