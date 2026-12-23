# Decision guides

Starting points for the proposals the `readiness` skill makes. Every proposal
uses the format at the end of this file. Tools change quickly: look for newer
options before proposing.

The skill does not only ask questions; for some aspects it proposes an answer,
with its reasons. These are its starting points.

## Protocol choice

| Situation                             | Default proposal                                                                      | Why                                                                                             |
| ------------------------------------- | ------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| We own both the server and the client | gRPC with protobuf, or a binary format over QUIC or WebSocket with versioned messages | one schema generates both sides; typed messages; streaming; a breaking-change check             |
| A browser client                      | Connect or gRPC-web                                                                   | browsers cannot speak plain gRPC; Connect serves gRPC and HTTP with JSON from the same schema   |
| An API offered to third parties       | HTTP with JSON and an OpenAPI document                                                | every client can call it without a code generator; gRPC can be offered alongside, never instead |
| Service to service, inside the system | gRPC                                                                                  | typed, fast, deadlines carried across calls                                                     |

Whatever the protocol, the schema is the single source, and its compatibility
check (for protobuf, `buf breaking`) runs in the gate. The versioning rules
apply on top: the protocol versioning page of the spec
(`wiki/spec/protocols/versioning.md`).

## Verification strategy

Pick tiers by risk, at design time, not after the code exists.

| Risk                                                         | Rust                                                                                                   | Python                                                                                                 |
| ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| Logic of one function                                        | unit tests                                                                                             | pytest                                                                                                 |
| State machines, invariants over many steps                   | proptest, bolero (property and stateful tests)                                                         | Hypothesis, including its stateful `RuleBasedStateMachine`                                             |
| Several actors sharing state; interleavings too many to list | a model in TLA+ or Quint, or Stateright in Rust; the property tests check the same numbered invariants | the same models (they are language-agnostic); the property tests carry the invariants into Python      |
| Thread interleavings in the code itself                      | loom (exhaustive), shuttle (randomised)                                                                | no mature equivalent; prefer designs without shared mutable state (asyncio, actors)                    |
| Distributed behaviour with network and time                  | deterministic simulation: turmoil, madsim                                                              | limited: trio's `MockClock` with autojump makes time deterministic; for anything larger, a model       |
| Untrusted bytes                                              | cargo-fuzz (libFuzzer), bolero                                                                         | Atheris; Hypothesis for structured input                                                               |
| Undefined behaviour in `unsafe`                              | Miri                                                                                                   | not applicable                                                                                         |
| Proof that a function meets its specification                | Kani (bounded model checking, the easiest start), Verus or Creusot (full proofs)                       | CrossHair (symbolic execution against contracts), deal or icontract contracts; Nagini (research-grade) |
| Wire compatibility                                           | golden bytes per version                                                                               | golden files (inline-snapshot, syrupy)                                                                 |
| HTTP API against its schema                                  | schemathesis                                                                                           | schemathesis                                                                                           |
| Tests that pass whatever the code does                       | cargo-mutants                                                                                          | mutmut                                                                                                 |
| Components together                                          | container end-to-end, nightly                                                                          | the same                                                                                               |
| The deployed system                                          | smoke tests against a real environment                                                                 | the same                                                                                               |
| Load                                                         | k6, or a custom harness                                                                                | Locust, k6                                                                                             |
| What only a person can judge                                 | the manual test book                                                                                   | the same                                                                                               |

- **Python is more limited** at the formal end: there is nothing like Kani or
  Verus in production use, and no loom. Its strengths are Hypothesis (one of the
  best property-testing libraries in any language) and contracts checked by
  CrossHair. The language-agnostic tiers (models, end-to-end, deployed smoke,
  load, manual) are the same in both.
- **When to propose a model (TLA+, Quint).** When several actors share state and
  the interleavings are past what a person can enumerate: replication, leases,
  reconnect and migration flows, distributed locks. Not for a single service
  with a database transaction around each request.
- **When to propose proofs (Kani, Verus).** For small, critical, stable
  functions: parsers, arithmetic on money or time, the core of a state machine.
  Not for code that changes every week.
- **Commercial or hosted provers** (for example Harmonic's Aristotle, built on
  Lean) are mentioned as "would need a licence".
- **Keeping up.** Tools in this area change quickly. The list above is a
  starting point.

## Dependencies and licences

| Check                                                        | Rust                                                                  | Python                                    | Any language                                                             |
| ------------------------------------------------------------ | --------------------------------------------------------------------- | ----------------------------------------- | ------------------------------------------------------------------------ |
| Licences against an allow-list                               | cargo-deny `licenses`                                                 | pip-licenses                              | —                                                                        |
| Known vulnerabilities                                        | cargo-deny `advisories` (RustSec); cargo-audit adds nothing beyond it | uv audit, pip-audit                       | OSV-Scanner                                                              |
| Unwanted or duplicate packages, untrusted sources            | cargo-deny `bans`, `sources`                                          | deptry for unused or missing dependencies | —                                                                        |
| Bill of materials                                            | cargo-cyclonedx                                                       | cyclonedx-py                              | syft, then grype to scan it                                              |
| Keeping dependencies current                                 | —                                                                     | —                                         | Renovate or Dependabot                                                   |
| Health of the projects we depend on                          | —                                                                     | —                                         | OpenSSF Scorecard                                                        |
| Malicious packages, reachability, policy across repositories | —                                                                     | —                                         | commercial: Snyk, Socket, GitHub Advanced Security, would need a licence |

The licence and advisory checks run in the gate on every change, and again
nightly, because a new advisory can appear without any change to the code.

## How to recommend

Every proposal the skill makes has the same shape:

```markdown
**Proposal:** gRPC with protobuf between the desktop client and the API.
**Why:** both ends are ours; one schema generates both; `buf breaking` checks compatibility in the gate.
**Based on:** the user, in session: "the desktop client is ours"; [architecture](../spec/architecture.md#clients); [NFR: latency](nfr.md#latency).
**Assumptions:** no browser client is planned. If one is, see Connect.
**Tools:** all open source.
```

- **Based on** cites wiki pages with anchors, or quotes the conversation. When
  the user agrees, the decision goes into the daily log with the quotes, so the
  source survives the conversation.
- **Assumptions** lists what the agent supposed without a source. An unmarked
  assumption is the most common way a reasonable-looking recommendation turns
  out wrong.
- **Tools** says whether anything proposed is commercial. By default the agent
  proposes open source only; a commercial tool is only mentioned, as "would need
  a licence".
