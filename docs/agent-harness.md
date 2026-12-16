# Agent Harness — Phase 3

## Purpose and boundary

The harness owns orchestration, not model intelligence or 3D truth. It accepts a provider-neutral structured response, routes requested tools through a local registry, enforces policy and execution limits, and records tool-call outcomes. Model SDKs, HTTP clients, credentials, UI code, and application adapters must remain outside this crate.

A provider implementation receives an `AgentRequest` containing the task ID, bounded message history, tool descriptors, and turn index. It returns an `AgentResponse` containing assistant text, structured tool calls, and a finish reason. Generated text is never interpreted as executable code.

## Execution contract

1. The caller supplies a non-empty task ID and initial messages.
2. The runtime validates the context budget and cancellation state.
3. The provider receives only registered tool descriptors.
4. Each tool call must have a unique call ID, a registered tool name, and valid JSON input.
5. The permission policy must explicitly allow the tool. Tools marked as requiring confirmation also require a separate confirmation grant.
6. The runtime journals a Started record before invoking a tool.
7. Tool output must be valid JSON and fit the configured output limit.
8. The normalized result is returned to the provider as a Tool message.
9. The run ends on a response without tool calls, cancellation, or a configured limit.

Permission defaults to deny-all. Allow-listing and confirmation are distinct checks. A provider cannot grant itself permissions by requesting a tool.

## Limits and cancellation

The default limits are 12 provider turns, 32 tool calls, 128 KiB of message content, and 256 KiB per tool output. Callers can provide stricter limits. Limits are deterministic guardrails, not token-count estimates.

The cancellation handle is an atomic flag that callers can set from another thread. Cancellation is checked before provider turns and before each tool execution. A caller explicitly clears the flag before starting a new run if that is intended.

## Journal and recovery

The execution journal is serializable JSON and records call IDs, tool names, inputs, states, outputs, and errors. It rejects duplicate IDs and malformed JSON. On recovery, a persisted Started record can be marked Interrupted. Interrupted calls are not replayed automatically: a tool may have performed an external side effect before the process stopped. A higher-level adapter must reconcile that side effect or request an explicit user-approved retry with a new idempotency strategy.

The current journal is held in memory by the runtime. Persistence is enabled through export/import; durable atomic storage and cross-process locking belong to the host application and are not claimed here.

## Security and trust boundary

- Provider output is untrusted data.
- Tool inputs and outputs are JSON-validated, but semantic validation remains the responsibility of each tool.
- Tools must validate paths, resource identifiers, scene revisions, and domain-specific invariants themselves.
- No shell, filesystem, network, or arbitrary-code tool is built into this crate.
- Credentials and provider secrets must not be placed in prompts, journals, or tool results.
- Confirmation grants must originate in a trusted host UI or policy layer, never from model output.

## Implemented scope and known limits

Implemented: provider trait, request/response protocol, tool registry, explicit permission and confirmation policy, bounded orchestration loop, cancellation flag, structured tool results, execution journal export/import, interrupted-call marking, duplicate-call protection, and unit tests using a deterministic fake provider.

Not implemented: vendor provider adapters, streaming, token-aware context compaction, persistent journal storage, UI confirmation dialogs, parallel tool execution, multi-agent delegation, sandboxing, or automatic retries. These are deliberately separate integration tasks rather than implied capabilities of the core harness.
