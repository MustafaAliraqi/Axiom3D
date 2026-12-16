# Adapter SDK v1

The axiom-adapter-sdk crate defines a versioned capability contract. Adapters
identify the application and version, declare supported features and limitations,
and negotiate the host's required feature set before any operation is attempted.

The SDK intentionally separates capability presence from successful execution.
A host must inspect missing features and must not silently emulate unsupported
features. Requests and responses carry request IDs; failures are structured.

## Compatibility

Major versions must match. An adapter built against an older minor SDK can be used
by a newer compatible host; an adapter requiring a newer minor version is rejected.
Patch versions do not affect compatibility.

## Adapter implementation

Implement the Adapter trait in a host-specific crate. The trait does not grant
process, filesystem or network permissions. The host owns sandboxing, user
confirmation, cancellation, timeouts and artifact policy.

The Blender JSONL bridge and Godot editor plugin are separate application-side
implementations. This initial SDK does not yet provide a process supervisor or
built-in Rust client for either bridge.
