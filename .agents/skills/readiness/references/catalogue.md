# Readiness catalogue

The aspects a project considers before production. At kickoff the `readiness`
skill creates one page per aspect, `wiki/readiness/<area>-<aspect>.md`, at
`level: unexamined`: the area slug from the table below, the aspect slug the
aspect's name in kebab-case (`data-backups-and-restore.md`).

| #   | Area                        | Slug             | Where its design lives in `wiki/spec/`         | Critical by default |
| --- | --------------------------- | ---------------- | ---------------------------------------------- | ------------------- |
| 1   | Product and domain          | `product`        | `domain/`, `terminology.md`                    |                     |
| 2   | Architecture                | `architecture`   | `architecture.md`, `protocols/`, `operations/` |                     |
| 3   | Data                        | `data`           | `data/`                                        | yes                 |
| 4   | Services                    | `services`       | `components/`, `operations/`                   |                     |
| 5   | Clients and frontend        | `clients`        | `components/`                                  |                     |
| 6   | Identity                    | `identity`       | `identity/`                                    | yes                 |
| 7   | Security                    | `security`       | `security/`                                    | yes                 |
| 8   | Infrastructure              | `infrastructure` | `infrastructure/`                              |                     |
| 9   | Delivery                    | `delivery`       | `delivery/`                                    | yes                 |
| 10  | Observability               | `observability`  | `observability/`                               |                     |
| 11  | Operations                  | `operations`     | `operations/`, `../runbooks/`                  |                     |
| 12  | Testing and verification    | `testing`        | `testing/`                                     |                     |
| 13  | Legal and compliance        | `legal`          | `domain/`                                      |                     |
| 14  | Documentation and ownership | `documentation`  | the book (`book/`)                             |                     |

The protocol aspects of area 2 are written in `protocols/` and named
`protocols-<aspect>.md` (`protocols-versioning.md`), because that is where their
design lives.

The questions are the ones the agent asks; the right-hand column is what
`verified` means for that aspect. Domain-specific aspects (payments, file
uploads, search, machine learning) are optional modules added at kickoff.

### 1. Product and domain

| Aspect                       | Questions                                                            | Verified when                    |
| ---------------------------- | -------------------------------------------------------------------- | -------------------------------- |
| Scope                        | What is in, what is explicitly out?                                  | scope page reviewed by the owner |
| Terminology and domain model | Every term defined once, with its code name?                         | terminology page validated       |
| User workflows               | The main flows, their edge cases and end states?                     | each edge case names its test    |
| Non-functional requirements  | Latency, throughput, data volume, growth, availability target (SLO)? | load test against the numbers    |

### 2. Architecture

| Aspect                                | Questions                                                                                                 | Verified when                                                                                                   |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Components and boundaries             | Which component owns which data? Who may write it?                                                        | architecture page validated; layering checked by a lint or import rule                                          |
| Protocol choice                       | Which protocol between each pair of components and between server and clients? (guide below)              | the schema is the single source; clients and servers generated from it                                          |
| Protocol versioning and compatibility | How does a change to a sent structure stay compatible? Which old clients must keep working, for how long? | every message has a version and a delivery class; golden bytes per version; a breaking-change check in the gate |
| Consistency and concurrency           | Transactions, idempotency, ordering, conflict resolution?                                                 | property tests or a model (guide below)                                                                         |
| Timeouts, retries, backpressure       | Every timer listed, with the inequalities between them? What degrades when a dependency is down?          | inequalities checked at startup; failure-injection tests                                                        |

### 3. Data

| Aspect                | Questions                                                                                                                            | Verified when                                                 |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| Schema and migrations | How are migrations written, reviewed and ordered against deploys? Can every migration run with the previous code version still live? | migrations tested forward on a copy of production-shaped data |
| Lifecycle             | Retention, deletion, archiving per kind of data?                                                                                     | deletion jobs tested                                          |
| Backups and restore   | What, how often, where; RPO and RTO?                                                                                                 | a restore rehearsed (needed for `operable`)                   |
| Personal data         | Which fields are personal? Legal basis, residency, export and erasure on request?                                                    | a data inventory; erasure tested end to end                   |
| Caches and indexes    | What invalidates each cache? Can every index be rebuilt?                                                                             | invalidation tested; rebuild procedure in a runbook           |

### 4. Services

| Aspect                        | Questions                                                                     | Verified when                                            |
| ----------------------------- | ----------------------------------------------------------------------------- | -------------------------------------------------------- |
| Configuration                 | Where does each setting come from? Validated at startup? Secrets kept apart?  | startup fails on bad configuration, tested               |
| Errors and failure boundaries | What may crash, what must never? How do errors reach the caller and the logs? | panics banned by lint where required; error paths tested |
| Shutdown                      | Graceful drain, in-flight work, deadlines?                                    | shutdown tested under load                               |
| Background jobs and queues    | Retries, poison messages, idempotency, ordering?                              | property or integration tests                            |
| Notifications                 | Email, push: provider, templates, bounces, unsubscribe?                       | delivery tested against a stand-in                       |

### 5. Clients and frontend

| Aspect                     | Questions                                                                          | Verified when                                                                  |
| -------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| UI states                  | Empty, loading, error, offline, partial data?                                      | each state rendered in a test or the manual test book                          |
| Client and server versions | Which client versions must the server accept? How is an old client told to update? | compatibility tests between the oldest supported client and the current server |
| Accessibility              | Which standard (WCAG level)?                                                       | automated checks plus a manual pass                                            |
| Localisation               | Languages, formats, right-to-left?                                                 | strings externalised; a pseudo-locale test                                     |
| Performance budget         | Start time, bundle size, frame time?                                               | measured in CI                                                                 |
| Distribution and updates   | How does a client get installed and updated? Signed?                               | update path tested                                                             |

### 6. Identity

| Aspect                | Questions                                           | Verified when                                                          |
| --------------------- | --------------------------------------------------- | ---------------------------------------------------------------------- |
| Authentication        | Which provider and flows? MFA?                      | flows tested end to end                                                |
| Authorisation         | The permission model; where is each check enforced? | a test per permission boundary, including the denied case              |
| Sessions and tokens   | Lifetime, refresh, revocation, logout everywhere?   | revocation tested                                                      |
| Tenancy and isolation | Can one tenant ever see another's data?             | isolation tests on every data path                                     |
| Account lifecycle     | Sign-up, recovery, deletion?                        | deletion removes or anonymises everything listed in the data inventory |

### 7. Security

| Aspect                    | Questions                                                                                   | Verified when                                                |
| ------------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Threat model              | Trust boundaries, attackers, assets?                                                        | threat model page reviewed; each threat maps to a control    |
| Secrets                   | Where stored, who can read them, how rotated?                                               | rotation rehearsed (for `operable`)                          |
| Encryption                | In transit everywhere? At rest? Who holds the keys?                                         | TLS enforced by configuration; checked in the deployed smoke |
| Untrusted input           | Every decoder of external bytes listed?                                                     | fuzzed nightly; no panic on any input                        |
| Dependencies and licences | Licence of every dependency, advisories, unwanted crates or packages, sources (guide below) | the audit runs in the gate and nightly                       |
| Abuse and rate limits     | Per user, per IP, per tenant? What is expensive to call?                                    | limits tested                                                |
| Audit log                 | Which actions must be traceable to a person?                                                | entries asserted in tests                                    |
| Vulnerability disclosure  | How does an outsider report a flaw?                                                         | a published contact                                          |

### 8. Infrastructure

| Aspect                        | Questions                                                | Verified when                                               |
| ----------------------------- | -------------------------------------------------------- | ----------------------------------------------------------- |
| Environments                  | Which ones, and how close is staging to production?      | the same code builds every environment                      |
| Infrastructure as code        | Is everything created from code? Drift detected?         | plan shows no drift                                         |
| Network, DNS and certificates | Who renews certificates? What is exposed?                | renewal automatic and alerted on                            |
| Compute and scaling           | Limits, autoscaling, cold start?                         | load test                                                   |
| Regions and disaster recovery | Single region acceptable? RPO and RTO for a region loss? | a recovery rehearsed, or the risk accepted in an assessment |
| Cost                          | Budget, alerts, the cost of each growth step?            | budget alerts configured                                    |

### 9. Delivery

| Aspect                     | Questions                                                      | Verified when                                                |
| -------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------ |
| CI and reproducible builds | Same inputs, same output? Pinned toolchains?                   | locked builds in CI                                          |
| Versioning and release     | How is a release numbered, tagged, announced?                  | release recipe                                               |
| Deploy and rollback        | Strategy (rolling, blue-green, canary)? How long to roll back? | a rollback rehearsed (for `operable`)                        |
| Feature flags              | Which, who flips them, when are they removed?                  | flags listed with an owner and an end date                   |
| Deploy order               | Which component goes first when a change spans several?        | the order written and checked against protocol compatibility |

### 10. Observability

| Aspect  | Questions                                                   | Verified when                                         |
| ------- | ----------------------------------------------------------- | ----------------------------------------------------- |
| Logs    | Structured? Each line an operator may act on is catalogued? | catalogue entries for every warning and error         |
| Tracing | Spans across every component boundary?                      | a trace crosses the whole flow in the end-to-end tier |
| Metrics | The SLO signals, saturation, queue depths?                  | dashboards built from code                            |
| Alerts  | Tied to SLOs, each with a runbook?                          | every alert links a runbook                           |

### 11. Operations

| Aspect                  | Questions                                                                | Verified when                             |
| ----------------------- | ------------------------------------------------------------------------ | ----------------------------------------- |
| Runbooks                | One per alert and per known failure?                                     | each tried at least once                  |
| On-call and escalation  | Who is paged, how, and who is next?                                      | a test page sent                          |
| Incidents               | The process, and where post-mortems go?                                  | the template exists; the first drill done |
| Capacity                | When does the next limit hit?                                            | a forecast in an assessment               |
| Admin and support tools | How does support look up and fix a user's state without database access? | the tools exist and are audited           |

### 12. Testing and verification

| Aspect                | Questions                                                                                    | Verified when                                                          |
| --------------------- | -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Verification strategy | Which tiers, and which formal methods, for which risks? Decided at design time (guide below) | the strategy page lists each risk with the tier that covers it         |
| Test quality          | Would the tests notice if the code were wrong?                                               | each test shown red before green; mutation testing on critical modules |
| Manual tests          | What can only a person judge (feel, latency, real devices)?                                  | the manual test book records which build each pass covered             |

### 13. Legal and compliance

| Aspect            | Questions                                                 | Verified when                 |
| ----------------- | --------------------------------------------------------- | ----------------------------- |
| Licences          | The project's own licence; obligations from dependencies? | the dependency audit (area 7) |
| Privacy and terms | Privacy policy, terms of use, cookie rules?               | published and reviewed        |
| Sector rules      | Any regulation specific to the domain or market?          | an assessment                 |

### 14. Documentation and ownership

| Aspect            | Questions                                                   | Verified when                               |
| ----------------- | ----------------------------------------------------------- | ------------------------------------------- |
| Documentation     | Does the book cover onboarding, architecture and readiness? | every chapter has sources and none is stale |
| API documentation | Generated from the schema?                                  | built in CI                                 |
| Ownership         | Who owns each component and each readiness page?            | `owner` set on every page                   |
