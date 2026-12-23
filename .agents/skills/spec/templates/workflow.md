---
status: draft
created: YYYY-MM-DD
updated: YYYY-MM-DD
covers: []                     # the code of every component in the flow
---

# Workflow: <name>

One sentence: what this flow achieves and when it starts.

## Actors

| Actor | Role in this flow |
| ----- | ----------------- |

## Preconditions

## Sequence

```mermaid
sequenceDiagram
    participant A as <actor>
    participant B as <actor>
    A->>B: <message>
```

Every message named here is defined in its owning component's page. Link to it;
do not restate its fields.

## Per-actor view

What each actor knows, stores and decides at each step, one subsection per
actor.

## Edge cases

| Case | What happens | Covered by test |
| ---- | ------------ | --------------- |

## End states

Every way this flow can finish, and the state each actor is left in.

## Related documents

- [Terminology](../terminology.md)
- [Architecture](../architecture.md)
