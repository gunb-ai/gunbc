# gunbc — Design

`README.md` and `CLAUDE.md` symlink here; this is the single source of truth. It is a projection of `gunbc.design_document` and `gunbc.design_argument` and is never hand-edited. v1 is the `gunbc` CLI and v2's seed; v2 is active.

The document is an argument. Each section states one claim, rendered from its `gunbc.design_argument` row, and names the symbol to cite it by; sections carry no numbers, so cite a section by its symbol, never by its position. The argument graph — which claims each claim rests on — is checked in `gunbc.design_argument` (`std.syllogism` `argument_form_is_valid`: every claim reachable from the commitments, acyclic, closed, uniquely identified). That check establishes a well-formed graph over string statements; whether a conclusion follows from its premises remains a judgment. The order of sections is for reading only. The principles apply to this document too.

It carries reasoning only, because it is loaded in full on every turn of every session while ledgers grow without bound. The ledgers live apart: recurring failure modes one class per file under `dag/gunbc/recurring_failure_mode/`, declared rung drops under `gunbc.rung_drop` (combined views of both: `gunbc.instruments.docs_projection_gate` `regen`), and dated operator rulings one ruling per file under `dag/gunbc/design_ruling/`, cited below by symbol. A plan's authority is its `.dag` carrier; generated plan markdown whose only consumer is ProjectDocumentation is not a checkout artifact (ruling `gunbc.design_ruling.project_documentation_projections_are_not_checkout_artifacts::project_documentation_projections_are_not_checkout_artifacts`). Write it on demand (`gunbc.plan_documentation` `plan_documentation_wet`). Plans that still project committed markdown stay linked from the section that governs them.

---

## Purpose and method

### Purpose

**gunbc exists to make complex work safe, efficient and predictable.**

| Goal | What it means in practice |
| --- | --- |
| **Safe** | Invalid states and actions are prevented where the model allows it. Remaining failures and uncertainty stay explicit. Every action stays within its authority. |
| **Efficient** | The process does justified work, reuses valid results, keeps no competing definitions, and creates no unnecessary work for authors, reviewers, operators or future maintainers. |
| **Predictable** | Inputs, dependencies, decisions, effects and failure behavior are explicit enough to explain what happens and why. External uncertainty has a defined place in the model. |

Predictable does not mean the world is predictable. A network request can have an unknown outcome while the system's response to that unknown is exactly specified. What is predictable is the process, including how it handles uncertainty.

### How designs are evaluated

These are choices the project makes, not conclusions derived here. We adopt **human time is the common measure of design cost, across running, recovery and change**, including the time asked of everyone who depends on the process: cost is time to run, a silent wrong answer is time to recover paid later at interest, and complexity is time to change. These perspectives overlap — efficiency matters throughout the lifecycle, while safety and predictability constrain how work is performed. And **agreement between parties is possible only across time, on what stays stable under it**, which is why grounding (below) points at shared, time-stable frameworks.

### The method

**We reason from explicit goals, facts and assumptions; separate concerns that have distinct meanings or authorities; order their composition by their real dependencies; and decompose until each part has one independently meaningful responsibility and an explicit contract.**

We **choose** this architecture because it serves the purpose. Four ideas, each answering a different question:

| Idea | Question it answers |
| --- | --- |
| **First-principles reasoning** | Which goals, definitions, facts or assumptions justify this decision? |
| **Separation of concerns** | Which meanings and decisions must stay independently understandable and governable? |
| **Dependency order** | What must be established before this conclusion or decision is justified? |
| **Explicit composition** | Where, and under what contract, do separate concerns come together into one process? |

**Dependency order is a partial order, not a staircase.** Two concerns that do not depend on each other have no order between them. A provider's contract and a workflow's waiting budget are independent inputs: both must exist before a request is planned, and neither comes first. **Execution order is a separate fact**: obtain a credential before using it, receive an operation identity before polling it, observe completion before claiming convergence. Those temporal dependencies are modeled inside the process where they hold; they are not the order the architecture is organized by.

The sources are D. L. Parnas, "On the Criteria To Be Used in Decomposing Systems into Modules" (CACM, 1972), which decomposes so that a change to one design decision does not propagate, and E. W. Dijkstra, "On the role of scientific thought" (EWD447, 1974), which studies one aspect at a time while staying aware of the whole. Neither implies one universal sequence.

**A concern** is a meaning, fact, decision or effect that can be understood and governed on its own: it has its own authority, can vary independently, needs its own evidence, or has its own failure conditions.

**The review question that makes separation observable:** *if this decision changes while its public contract stays stable, which other parts must change, and why?* Two consequences: **equal values are not equal concerns** — seven occurrences of "30 seconds" justify asking whether one policy was copied, and do not by themselves establish that all seven are one policy; and **different representations are not competing authorities** — a duration and its rendered wire string `"600s"` can be two representations of one fact, and the defect is a wire encoding that independently chooses, alters or duplicates the value.

**What the method asks of an implementation.** These are obligations the method sets; choosing the architecture does not establish them, and an implementation establishes them where its evidence shows it does.

- **Efficient:** define each rule at its authority and reuse its definitions and valid results. Re-evaluate it when changed inputs, elapsed time or a trust boundary requires fresh validation, and reuse evidence only while its scope and validity conditions hold. Concerns with no logical dependency can be understood independently; their executions may overlap when their effects, temporal requirements and resource constraints permit it.
- **Safe:** reject an invalid state at the earliest boundary that has the information and authority to decide it. Composition owns the checks that depend on several concerns. Keep later checks where changing state or a trust boundary requires them.
- **Predictable:** declare the dependencies needed to explain behavior and change impact, establish where the implementation respects that model, and make missing or uncertain dependencies explicit.

**Applying it: five questions.** These explain the method; they are not a fixed layer model, and an example need not have an interesting answer to every one.

1. **Why does this process exist?** What result do we want, and which outcomes are unacceptable?
2. **What are its distinct concerns?** Which meanings, facts, choices and effects need separate treatment?
3. **What does each concern depend on?** Who supplies its inputs and governs its decisions?
4. **How do the parts compose into a process?** Where are compatibility, authority and ordering established?
5. **How do we establish and preserve correctness?** What is guaranteed, what is observed, and what remains a judgment?

*Cite as* `gunbc.design_argument::method_separate_order_compose`.

### Atomic concerns

**A concern is atomic at a boundary when its contract presents one coherent responsibility, its relevant decisions and dependencies are explicit or delegated to named authorities, and further decomposition would expose no other independently governed decision there.**

An atom is not a field, a type, a function or a file. Questions that suggest a part hides more than one responsibility — investigate them; none is an automatic reason to split:

- Do its decisions have different authorities?
- Can they vary independently?
- Do they need different evidence?
- Do they have different failure or refusal conditions? One coherent operation can have several refusal conditions; different errors do not by themselves mean different responsibilities.
- Can they disagree without either being malformed?

Mathematical concepts, upstream contracts and opaque interfaces can supply an atomic boundary; none establishes atomicity by itself. The test for any further split is *what independently meaningful decision would it expose?* — otherwise "atomic" becomes an invitation to add machinery forever. **Atomic to its consumer:** a concern may be atomic where it is used while its internal structure is owned elsewhere. An application consumes a duration; it does not reimplement the algebra of quantities.

*Cite as* `gunbc.design_argument::atomic_concern`.

### Composition: model the causes, derive the consequences

**Model the independently governed facts, relationships, constraints and choices that determine an outcome, and compose them under an explicit contract that receives the decisions owned elsewhere and owns the rule that combines them; wherever that composition determines the answer, the answer is derived from it and never independently specified.**

A planner that combines a provider limit, a workflow policy and a current observation is doing real, necessary work: deciding whether those inputs admit an action. It receives each independently owned decision explicitly and never quietly invents one. Bringing several concerns together is not fusion; fusion is a composition that hides or originates the decisions it should receive.

**Whenever you are about to specify an answer, first ask whether you should instead be modeling the world in which that answer follows** (ruling `gunbc.design_ruling.answers_follow_from_modeled_causes_2026_12_31::answers_follow_from_modeled_causes_2026_12_31`). This holds for quantities, classifications, eligibility, permissions, placement, behavior and structure alike, and from the first implementation, before there is a second case to generalize from. Where the model leaves a genuine choice, the choice is declared with its authority and scope.

*e.g.* how much load may a power circuit carry? The first three answers below can each have one definition and a cited source, and the third even takes a new circuit as data. None of them models the problem, even where every percentage is correct today, because a change to a cause leaves someone to edit its consequences by hand:

| Implementation | What it does |
| --- | --- |
| Every circuit gets 80% | generalizes a rule past the subjects it governs |
| Breakers get 80%, strips get 100% | encodes the answers |
| Each circuit declares its own percentage, with a citation | centralizes the answers |
| The applicable regulation, the equipment's specification, the installation and the operator's policy compose to the allowable load | models the problem |

Authors and reviewers ask three questions:

1. What determines this answer? Trace it back to independently meaningful facts, rules, constraints and choices. Could anything supplied to the decision, or written down as its result, be derived from them instead?
2. Can the model distinguish every case it needs to? Look for two materially different situations that reach the decision with identical inputs and need different answers.
3. Does the answer respond correctly to change? For a derived answer, show a change to a cause that must move it, in a test that goes red when the derivation is bypassed. Where the contract admits a meaningful change that must leave the answer alone, show that too. A genuine independent choice owes no derivation test.

The second question finds the circuit defect in a signature: at revision `30b896ba1a5` `gunbc.fleet.circuit_power_plan::goal_of` receives only a rating, so an equally rated breaker and strip cannot get different answers. The model also keeps apart three conclusions that are easy to merge: a rule does not apply, whether it applies is unknown, and no applicable rule exists. It goes as deep as the answers in use depend on, and no deeper.

**"Underived" is the operator's word for a change that breaks this claim, and it is complete as said** (ruling `gunbc.design_ruling.underived_names_a_missing_derivation_2026_12_31::underived_names_a_missing_derivation_2026_12_31`). "Derive it", or saying that there is not enough derivation or generalization, means the same. The operator owes no example and no reason, and the author does not ask for one. The author stops, starts from the premise that the approach is wrong rather than its wording or its values, lists every answer the change writes down and every case it gives code of its own, and traces each to what determines it. Wherever the trace finds a missing derivation, the author redoes the design so that the answer follows, and an ordinary new case is data (*Root generalization*). The reply names what was written by hand and is now gone, what determines it instead, and a change to a cause that moves the answer. An answer that survives the trace is shown, not asserted: a derivation by the change to a cause that moves it, a genuine choice by whose it is and over what scope. Citing the values, moving them to one place or adding the missing row does not answer it.

*Cite as* `gunbc.design_argument::explicit_composition`.

### Grounding

**A fact is grounded only by pointing at a shared, time-stable framework (mathematics, physics, a cited upstream specification), never at an internal taxonomy.**

Because time is the one value we assume is shared and agreement holds only on what is stable over time, a fact's authority is a framework others can check, not a name we coined. *External upstreams* and the substrate below apply this.

*Cite as* `gunbc.design_argument::grounding_is_intersubjective`.

### The limit: reduce convention to necessity

**The deepest shared framework is physics, so the aim is to replace convention with necessity until nothing arbitrary survives.**

This is why the corpus models the universal frameworks and real upstreams rather than independently re-coining their meanings. A transparent reference can expose the same authority under a useful name; its declared relationship preserves that authority. An independently governed policy remains an explicit choice, not a fact deduced from physics. Safety has its own measure, used throughout: how far each error class has climbed from runtime harm toward structural impossibility.

*Cite as* `gunbc.design_argument::reduce_to_physics`.

## Worked examples

Two problems sorted by the method, read at revision `8d22701ad6ca`. The findings are dated, scoped specimens; fixing them is tracked by their owners and is not a precondition of this document. The acceptance question for the whole document is the one these examples answer: *can someone take an unfamiliar complex problem, identify its atomic concerns and dependencies, compose them into a process, and explain both what the result guarantees and what remains uncertain?*

### Integers: meaning, operations, constraints, realization

`std.integer` separates five things a typical language fuses into `int`:

| Concern | Where | What it is |
| --- | --- | --- |
| What an integer **means** | `std.integer::Int` (`NonNegative { n: Nat }` or `Negative { pred: Nat }`); `UInt = Nat` | the mathematical value: one zero, no width |
| How naturals and integers **relate** | `std.integer::nat_to_int` | a declared injection and the only implicit route between the two types (total, exact, pure, commuting with add, mul and compare); the reverse is a checked crossing, `std.checked_arithmetic::checked_int_to_nat` |
| Which **operations** exist | `std.integer::int_ordered_ring` | an algebra over the type, not the type itself |
| Which **machine constraint** applies | `UInt8 = Compose<UInt, MachineWidth<8>>` … `UInt128` | width as its own axis: five widths across the signed and unsigned families give ten aliases of one composition, not ten independently specified numeric models |
| How a host **realizes** them | `kernel_grounding_rows` | a separate fact; the mathematical embedding is never read off it |

**The limit, stated in the model itself.** `std.integer` records that `UInt8` is still phantom today: transparent to `Int` at a function parameter, so a bare `Int` reaches a `UInt8` parameter unchecked — a floor receipt observed `256` crossing a `UInt8` parameter in `test.claim.machine_word_witness`. The intended model is now decided (ruling `gunbc.design_ruling.machine_width_composition_has_an_intersection_carrier::machine_width_composition_has_an_intersection_carrier`): `Compose<UInt, MachineWidth<N>>` denotes an intersection — the algebra value restricted to the machine interval, with the width retained in its type — not a transparent alias of `UInt`. Recording that ruling claims no runtime or emitted-width guarantee: the range is enforced only once the checked width mint and its target realization land together. **A good model expresses the intended separation; a guarantee requires the production path to enforce it.** A declaration's name establishes nothing on its own.

### A Google operation within a budget

**The process:** perform a Google IAM operation within the caller's time budget, using a credential whose validity is known, and report what actually happened.

**1. Why it exists, and what is unacceptable.** We want the operation done, or a typed account of why not. Unacceptable: admitting a new attempt after its local budget is exhausted or with a credential that fails the applicable admission checks; waiting past the remaining budget (the transport honors the admitted budget during execution — checking it just before sending is necessary, not sufficient); claiming success that was not observed; reissuing a non-idempotent mutation because a response was lost; a refusal that arrives only as an HTTP 400 when it could have been refused before sending. A local deadline does not stop an operation the remote side has already accepted — gRPC documents that `DEADLINE_EXCEEDED` can be returned when a state-changing operation completed — so the obligation is to bound the local wait and preserve uncertainty about any request that may already have taken effect.

**2. The distinct concerns, and who governs each.** The repair for a value "slammed into application code" follows the value's meaning and authority, not its spelling, and does not mean moving every number into the Google model.

| Concern | Authority |
| --- | --- |
| What a duration is: quantity, unit, scale | the shared quantity model, `std.measure::Second` (`Measure<Time, One, Nat>`) |
| What an instant is, and its clock domain | the clock and time model |
| Google's request fields and their wire encoding | that Google API's contract (protobuf `Duration` JSON form, e.g. `"600s"`) |
| Google's default and its conditional limits | the cited upstream contract, `extdeps.cloud.gcp.iam` |
| How long this workflow wants the credential to live | workflow policy |
| How long this workflow is willing to wait | workflow policy |
| When the credential actually expires | an observation: Google's response (`expireTime`) |
| How much budget remains for the next attempt | derived execution state |
| Rendering and enforcing a transport deadline | transport realization (`extdeps.http.client`, the REST transport) |
| Whether the remote work completed | response or readback evidence |
| Whether another attempt is permitted | the operation's retry semantics plus retry policy |

**3. Dependencies, and what the tree does today.**

- **The JWKS fetch budget is workflow policy, mis-typed.** `gunbc.auth.oidc_id_token_verification::google_oidc_jwks_fetch_max_seconds` is the string `"10"`, passed to `extdeps.http.client` `GetWithin`, which renders it as curl's `--max-time`. The endpoint is Google's; the ten seconds is the verifier's policy; the string form belongs only at the transport boundary — moving it into the Google model would fuse them again. Unit correctness, admissible range and transport sentinel behavior are three obligations: `std.measure::Second` admits zero, and to curl a zero timeout means no timeout, so retyping to `Second` establishes only the first. While `GetWithin` takes `max_seconds: NonEmptyStr`, any caller can bypass a stronger type.
- **The JWKS cache reuses keys on a local lifetime without the origin's freshness evidence.** Google directs verifiers to use the key response's `Cache-Control` to decide when to fetch again. `jwks_cache_decode` marks an entry fresh when the local age is below `google_oidc_jwks_cache_ttl_seconds` (3600), and the cache record keeps only `fetched_at` and `body`. The repair separates what the response permits (its directives and age — an observation), what the verifier is willing to retain (policy; a one-hour cap can be legitimate), and the reuse decision (their composition). The origin's response is not just a second duration: its directives can require validation or prohibit storage, and freshness is computed against the response's current age (RFC 9111). A local cap can shorten a permitted freshness interval; it cannot authorize reuse that requires validation or is prohibited.
- **The token-lifetime model flattens a conditional fact into a scalar.** Google documents a default and an ordinary maximum of one hour; up to twelve hours requires the service account to be allowed by the organization-policy constraint `constraints/iam.allowServiceAccountCredentialLifetimeExtension`, and the response carries the actual `expireTime`. `extdeps.cloud.gcp.iam::default_token_lifetime` holds `default_seconds: 3600, max_seconds: 43200` with no representation of that condition, the inspected production request paths do not consume it, and `GenerateAccessToken` defaults its own input to the string `"3600s"`. The upstream model owes the provider default, the ordinary limit, the conditional extended limit and the condition for a named account; wiring the existing record into production would not be enough. A workflow may still deliberately cap at one hour.
- **`optional_impersonation` encodes the wire form in policy code and drops the observation.** `gunbc.auth.optional_impersonation` takes `lifetime_seconds: Int where range(min: 1, max: 3600)` — a retired where-refinement restating the ordinary limit — builds the wire value with `concat(to_string(lifetime_seconds), "s")`, and returns the token while discarding `expire_time`. The workflow chooses a requested lifetime, the API model owns the legal range and the encoding, and any downstream claim that the credential is valid consumes the returned expiry. A checked constructor can refuse a request that breaks the modeled rule before sending; it cannot guarantee Google accepts it, and an observed expiry establishes a lifetime condition, not every aspect of validity.
- **"Poll budget ≤ token lifetime" relates two configured numbers.** `gunbc.auth.gcp_operation_wait::gcp_operation_budget_fits_actuation_allowance` checks 120 s ≤ 600 s. The wait derives 24 ticks from a 5 s cadence and `operation_wait_step` gives up only after reading at zero, so a running operation sees 25 reads and 24 sleeps; RPC time, scheduling delay and the credential's prior use are not deducted, and the observed expiry is not consumed. It therefore bounds no elapsed time, even for one wait: elapsed wait is sleep time plus RPC time plus other overhead, and the pacing budget bounds only the first. What it does well: the relation is named and stated once, and an unreadable operation is a typed outcome (`OperationWaitUnreadable`) that never reissues the create.
- **A candidate family: the approval-submit deadline.** The `submit_timeout` passed to `approval_file_stored_request` is 30 s at seven sites — inline in `approved_gcp_access`, `branch_run_grant`, `printer_execution_hold` and `printer_operator_approval`, and as the rows `gcp_iam_converge_submit_timeout`, `srv1_root_mutation_submit_timeout` and `microvm_runner_group_submit_timeout`. Equal values are a reason to ask, not a finding. If the seven are one decision (how long any caller waits for the broker to accept a submission), its ownership is consolidated; callers may still pass the shared policy explicitly, including a tighter remaining budget, because one authority does not require an implicit dependency. The review question decides it: if the broker's admission latency changed, would all seven change together?

**4. Composition, made visible.** Three stages, each consuming what the previous one observed (illustrative shape, not checked syntax):

```
// 1. Acquire the credential, keeping its returned expiry and identity.
token_request = iam.admit_token_request(provider_contract, observed_account_policy,
                    requested_lifetime: workflow.requested_lifetime)?        // refuses before send
credential    = execute_within(token_request, task_budget)?                  // Credential { secret, expires_at, principal }

// 2. Admit and execute the operation, consuming that credential and the REMAINING budget.
op_request    = iam.admit_operation(intent, credential,
                    now_wall: clock.wall_now(), now_mono: clock.monotonic_now(),
                    remaining: task_budget.remaining(now_mono))?             // refuses if expiry or budget does not admit it
outcome       = transport.execute(op_request)                                // honors the admitted budget during execution

// 3. Interpret or observe the outcome.
match outcome {
  Answered(response)       => iam.decode_operation(response)                 // keeps the accepted operation identity
  ProvenNotSent(reason)    => RefusedBeforeSend(reason)
  DeliveryUncertain(cause) => OutcomeUnknown(cause)   // a lost response does not establish whether the remote operation succeeded
}
// OutcomeUnknown resolves only by later observation (readback), never by re-issuing the mutation.
```

The composition owes: the original task deadline survives retries and is never renewed; each attempt gets only the remaining admitted budget, re-checked immediately before sending; encoding to the wire form is an explicit checked conversion; a timeout keeps the uncertainty about effects whenever the transport cannot establish what happened; and retrying follows the operation's real retry semantics. Clock domains stay explicit at the handoff: `expires_at` is a wall-clock instant from Google and the task deadline is monotonic, so composing them needs a clock observation and a stated uncertainty assumption such as bounded skew. There is not one "timeout": Google's client libraries distinguish the per-RPC timeout, the retry timeout (checked before starting a retry, so it does not bound an attempt already running) and the polling timeout.

**5. How the organization is judged.** A reviewer criterion says which question to ask; discriminating cases show whether the decomposition changed what the system can safely do. The result is a list of specific obligations, established guarantees and remaining gaps — never a score from counting populated rows or registered mechanisms.

| Probe | What the organized model should establish |
| --- | --- |
| Change the workflow's waiting budget | the provider contract keeps its meaning |
| Change the provider's accepted range | the request boundary consumes the revised contract, with no restated copy |
| Pass a value in the wrong unit | the boundary refuses, or performs an explicit checked conversion |
| Encode a value outside the transport's range | no wrapping or silent truncation |
| Spend the budget while queued or between retries | the next send is refused |
| Slow RPCs under a nominally small polling budget | any claimed elapsed-time guarantee accounts for request time, not just sleep ticks |
| Lose the response after a possible mutation | the outcome stays uncertain until the protocol allows a stronger conclusion |
| A response lost after an accepted effect | later observation can establish completion without issuing the mutation again |
| Bypass the checked planner | the production boundary still refuses, or the stated guarantee is lowered to match |
| Valid request, controlled successful provider responses | the admitted request reaches the intended production route and produces the expected result; a valid request alone cannot guarantee remote success |

## Meaning and authority

### Minimize redundancy

**Redundant work, whether duplicated, unnecessary or irrelevant, costs more to run, widens the surface where harm hides and adds complexity to maintain; a concept is modeled once and every use derived from it.**

Redundant work defers cost onto a later fixer or into a process destined to be thrown out; refusing it is refusing to spend someone's future time to buy the author's present convenience. It is removed along two directions of one move:

- **Horizontal — one concept, every scale and breadth.** Model a concept once and derive every use; at the right layer nanosecond memoization and broad infra deployment are the same concept. *e.g.* the integer widths in the worked example: one axis, not ten types.
- **Deep — every concept decomposed to grounded atoms.** Nothing is opaque that is not genuinely atomic. The move is `decompress → map → reduce`: reveal the structure the source names, map each part onto the concept that already exists (search the concept graph first), reduce duplicates. A `String` leaf hiding named parts is anemic modeling. *e.g.* `"LGA4926"` → `CpuSocket { package: LandGridArray, contact_count: 4926 }`, the number a grounded `Int` rather than a fresh enum.

The test that an edit *reduced* redundancy rather than moving it: **net concepts must not grow by re-invention.** Decomposing a leaf by minting a fresh authority for a concept that already exists is a failed decomposition. An additional name that transparently refers to the same identity adds no independent authority; a restriction or distinct identity must name the meaning it adds. Matching shapes alone establish neither duplication nor equivalence.

*Cite as* `gunbc.design_argument::minimize_redundancy`.

### Single authority

**Each independently governed meaning or decision has one authoritative definition at its declared scope; a second place that independently decides it is a fork, and one name carrying two materially different meanings is a meaning fork.**

The recurring violation is **an undeclared second authority for one meaning**: an additional name hides a copied definition or an independent decision that should still belong to its source. A transparent reference instead names the same identity and authority; one definition may also have several realizations, generated projections and enforcement points. None of these is an independent definition. A deliberate independent fork names its new scope and authority and records its provenance; it is judged on that declared contract, with no promise that it will later be merged. The dual defect is the **meaning fork**: within one naming surface and one declared version or epoch, holding a name constant may not silently change obligations, quality floor, refusal behavior, billing consequence or remedy. The same spelling in distinct scopes, or across a declared version transition, is legitimate; a materially different contract needs a materially different name.

Two corollaries. The import graph's only structural law is **acyclicity**: the `std`/`extdeps`/`compiler`/`workflow` folders are browsing conventions, not a direction rule. And a fact's home is its *layer of meaning*, not its file.

**The name-to-path mapping is a single authority too, and it runs one way.** Module `a.b.c` is stored at `<root(a)>/b/c.dag`, where `root(v2)` is `src/v2` and `root(a)` is `dag/a` for every other top-level namespace: paths follow names, never the reverse. A location that must be read out of a file is a second authority for one fact, and makes finding one module cost reading all of them. Which namespaces exist is declared top-down in `gunbc.source_layout`, and a file outside that layout is not compilable. The rule fixes where a module is stored, not which way imports point. A crossing between the trees is admitted when both namespaces have a row in that layout, either way, and refused when either has none (`v2.std.cross_tree.import_model` `cross_tree_import_admitted`) (ruling `gunbc.design_ruling.cross_tree_admission_is_namespace_membership::cross_tree_admission_is_namespace_membership`), enforced through the storage lookup.

**Cite the symbol, not the position.** A `file:line` pointer, or a section number, is a second, positional naming scheme that any edit above it silently invalidates. Name the module and symbol, spelled `module.path::decl` (`std.decl_ref` `declaration_ref_display_key`); a position is carried only where no symbol exists (a generated artifact, a data row, a line inside a blob), and then beside the symbol, never as the citation. A stale symbol is decidable from the `Node` tree; a position is not reachable from it at all. This document's own sections are cited the same way, by their `gunbc.design_argument` rows. When a citation's target moves, every citation moves with it in the same change.

**A shared secret has one admission too.** `gunbc.fleet.fleet_ssh_access` `fleet_authorized_keys` admits the fleet roster once, and every install route that completes an install and runs sshd on the resulting system seeds authorized_keys from that one roster; no route may hand-spell a second key list or name a single machine's row. The PXE autoinstall and host-reconcile routes already consumed it; the OCI Always Free launch is a sibling under this one rule, witnessed to carry the roster and red where the route omits it. The diskless runner-host boot medium is now covered by this same rule: `autoinstall.ssh` is a target-installer feature (Subiquity writes it under `/target` at postinstall), so a rendered autoinstall ssh section is not evidence of live authorization on a session that never completes an install or starts sshd; the route is closed instead by the runner_host_medium boot stage, which seeds the live session's own authorized_keys from the roster and is witnessed over the rendered live stage (ruling `gunbc.design_ruling.fleet_authorized_keys_on_every_install_route::fleet_authorized_keys_on_every_install_route`).

*Cite as* `gunbc.design_argument::single_authority`.

### Declared intent

**Every independently meaningful choice or relationship is declared or uniquely derived from declared contracts; where those contracts leave a choice that changes meaning, obligations or information loss, the language requires the author to state it.**

**Separation of concerns and refusing ambiguity are complementary.** Separation exposes meanings and decisions that can vary independently; the language then requires their relationship or the choice between them to be stated where the contracts do not determine it (ruling `gunbc.design_ruling.declared_intent_separates_independent_choices_2026_11_23::declared_intent_separates_independent_choices_2026_11_23`). Separating concerns does not by itself settle every ambiguity. A deterministic default can still silently choose a policy the author never expressed. The compiler preserves declared intent; it cannot infer an author's unspoken intention.

**Derivation is permitted; an undeclared decision is not.** Unique name or type resolution and the admitted implicit-safe conversions in *The closed, grounded substrate* can avoid repetitive spelling without hiding a choice. A fallback, conversion or default that chooses between materially different meanings, needs policy or loses information must obtain that decision from its declared authority. Familiar syntax, seed behavior and a target language's defaults supply no authority for a source-language decision.

**Value disposition is a language contract** (ruling `gunbc.design_ruling.value_disposition_and_named_binding_use_are_explicit_2026_11_23::value_disposition_and_named_binding_use_are_explicit_2026_11_23`). A value-producing expression in nonfinal statement position is consumed or explicitly discarded with `let _ = expr`; a named local binding, parameter binder, pattern binder or caught value must be read, otherwise its local binder is `_`. A statement producing no value needs no discard. A final expression transfers its value to the enclosing consumer and does not exempt an outer silent drop. The caller-visible argument name and the local parameter binder are separate concerns. The owning language judgment defines a read and preserves these distinctions through lowering; this rule does not introduce path-sensitive or linear use requirements.

**Acknowledgement establishes intention only.** An explicit discard does not establish successful validation, permission, safe resource release or fulfillment of another contract. A check that returns a value and an effect whose admission requires that value remain separate concerns joined by the required dependency. A discard must not fabricate that dependency, erase an admitted effect or turn a required refusal into success. The disposition rule preserves existing obligations; it does not itself create a new admission analysis.

**Type relationships declare what is shared and what changes** (ruling `gunbc.design_ruling.type_relationships_are_declared_and_transparent_reference_is_explicit_2026_11_23::type_relationships_are_declared_and_transparent_reference_is_explicit_2026_11_23`). These are distinctions the source model must preserve, not new grammar or a claim that every compiler route already enforces them:

| Relationship | Declared meaning |
| --- | --- |
| Transparent reference | Another name for the same type identity and authority; it adds no new restriction or conversion. |
| Restriction | A narrower admissible set with its condition and construction or proof obligation; it is not transparent interchangeability. |
| Distinct identity | An independently meaningful type identity, even when its representation is shared; crossings follow its declared contract. |
| Independent fork | A new authority with provenance from its source and its own scope; future changes do not acquire authority merely from that provenance. |

These concerns may compose: a distinct identity can also carry a restriction, and both obligations survive. The table is not a demand for a mutually exclusive link taxonomy. The relationship and how its source revision is selected or tracked are separate facts. Transparent reference concerns declaration identity and authority; value binding, value copying, storage sharing and ownership have their own contracts. The same relationship should be recognizable across language features where it applies. Transparent reference must be clear in its source form; the exact spelling is still a language-design decision. Today's interpretation of `type A = B` is compatibility evidence, not that decision, and the operator's comparison with `a = b` does not establish physical copying. Keep additional names and explicit forms few: reuse an existing relationship model before adding a form for a concrete consumer. The language model must carry the relationship before a surface spelling or realization can preserve it.

**These are obligations, not an enforcement receipt.** The implementation work states which authoring and execution paths enforce each distinction and retains a refused case with an accepted control. *The guarantee ladder* governs that claim; a planning row or this paragraph cannot raise it. Investigations stay bounded to concrete missing distinctions and use the proportionate evidence rule, without a permanent repository-wide ambiguity audit.

*Cite as* `gunbc.design_argument::declared_intent`.

### Interface, realization and policy

**A dependency's interface, the transport that realizes it, and the business policy that drives it are three facts with three homes, and the dispatch that selects a realization is itself realization.**

`extdeps/` owns a dependency's *interface shape*; *transport* (shell, REST, SDK) is one of N handlers bound to it; *business policy* (which base ref, which flag, how long to wait) is a workflow fact. Policy has leaked when an argv carries a literal it should receive as a parameter; transport has fused when an operation is forked per transport. The dispatch that selects a realization is itself realization, so it sits peripheral. The Google example above is this claim worked through one process.

*e.g.* one vendor concept once forked three ways by rigor — `CpuVendor`/`DramManufacturer` closed enums beside a stringly `GpuFacts.vendor` — dissolved into one generic `Vendor<Domain>` whose cited company entities live one file each in `extdeps/vendor/`. Likewise `dag/std/os.dag` projects per-vendor rows with no `match`, while the rows and the product-to-vendor dispatch live in `extdeps/os/`.

*Cite as* `gunbc.design_argument::interface_realization_policy`.

## Facts and evidence

### External upstreams

**Each independently versioned upstream product, implementation, engine, vendor or specification has its own extdeps module, and observations this repository makes are receipts in the observing layer, never facts of the upstream.**

Model the accepted universal frameworks (classical logic, set theory, algebra) faithfully, and in `extdeps/` the real upstream: cite the source, keep its real names, declare its version, model what the API actually returns — including its conditions, as the token-lifetime specimen shows. One concept, one authority unifies a shared interface or formal shape; it does not merge independently governed entities that inhabit it. A generic hub may define agnostic shapes but may not enumerate concrete products, dispatch among them, carry product version rows, or store consumer coverage state. A missing observation is a downstream coverage obligation, never an `Unobserved` property inside the upstream module.

```
extdeps.whatwg.html_navigation        shared standard
extdeps.browser.chromium              Chromium implementation
extdeps.browser.google_chrome         Chrome distribution
extdeps.automation.playwright         automation dependency
gunbc.served_surface_browser_support  support policy and evidence join
```

A Chrome change must not require editing Safari’s module. Adding Opera must not widen a generic browser-product enum.

*Cite as* `gunbc.design_argument::external_upstreams`.

### Epistemic humility

**Assert as deduced only what is deduced, prohibit only as much as the evidence supports, and assert what you are confident in: an inference is typed as a bet, neither deleted nor promoted.**

*The guarantee ladder* governs what the compiler can guarantee about a program; this governs what the corpus may assert about the world. The obligation is symmetric (ruling `gunbc.design_ruling.epistemic_humility_is_symmetric::epistemic_humility_is_symmetric`):

- **Do not assert as deduced what is only inferred.** An inference is a bet: typed as a bet, neither deleted nor promoted. A reader who consumes it as fact is the defect.
- **Do not over-generalize a prohibition.** Forbidding more than the evidence supports costs opportunities nobody sees, so it looks like rigor. This is not *Fail-closed*'s never-trap (claiming construction for an undecidable class); it is forbidding more of the world than the cited variables support.
- **Do assert what you are confident in.** A fact declined is a wall that does not exist. Under-asserting is not humility.

The homes: `extdeps.external_authority` `CitedFigureStanding` = `CitedToAuthority { authority }` | `TranscribedUncited { read_obligation }` carries a figure's evidentiary standing in its type, an uncited figure naming what would ground it; and `strategy.node_rental` `SupplierHypothesis`, whose only arm answering true requires a cited discriminator. The cautionary specimen: `product.node_power_envelope` `altra_two_dpc_ceilings` were self-declared `TranscribedUncited`, and `effective_data_rate` consumed them as a wall — a typed bet consumed as deduced fact, whatever the sources later say.

*Cite as* `gunbc.design_argument::epistemic_humility`.

## Representation and checking

### The closed, grounded substrate

**Concerns can be unified and decomposed mechanically only in a closed, grounded system, so a program is a bounded, forward dependency graph over a closed vocabulary, and operations come from inhabitance rather than per-type code.**

A program is a dependency graph over two primitives (`Node` + `Edge`) and a closed vocabulary of 6 connectives and 6 behaviors — `Value`, `Transform`, `Branch`, `Loop`, `Bind`, `Match`. Surface syntax is sugar that adds no power. Execution is **bounded and forward** (cyclic relations via acyclic encodings, recursion as sugar over `Loop`), so decidability and termination fall out rather than being separately proved.

In a closed system **a heuristic is never necessary**: the richer source always exists or can be written. Because the substrate is closed, emission, ingestion and coercion are **one** total decision procedure run in different directions — N models, not N×M adapters, every refusal a located, typed mismatch.

- *e.g.* `dag/std/algebra.dag` derives `Int.add` from `Int` inhabiting a ring; termination is *checked, not discovered* — `DescentEvidence = Strict | NonIncreasing | DescentUnknown` inhabits a `BoundedLattice` with bottom = fail-closed.
- *e.g.* **one grammar, read in both directions.** Ingest selects a production forward to fold surface syntax into a core `Node`; emit selects from the *same* rows backward, so a new target language is rows in `extdeps/languages/`, never an edit to the fold. Coercion is the same move sideways: a homomorphism check.

**Coercion is the implicit-safe subset of declared conversions** (ruling `gunbc.design_ruling.coercion_is_the_implicit_safe_subset::coercion_is_the_implicit_safe_subset`). An implicit route must be total, exact, semantics-preserving, unique, pure and consent-free; a phase that changes interpretation, needs proof, may lose information, needs a policy or has competing routes refuses implicit coercion, and the author names a conversion plan. Every phase stays represented in the typed program. Target realization may refuse to realize a plan but never decides whether a conversion is legal, so a target's cast table is not the source language's semantics. *e.g.* `Bool` does not implicitly inhabit `Int`; `true as Int` refuses unless it names a declared route such as `bool_indicator`; `std.integer::nat_to_int` is the declared route from `Nat`.

Where-refinements are retired in favour of checked constructors returning `Optional` (ruling `gunbc.design_ruling.where_refinements_retire_for_checked_constructors::where_refinements_retire_for_checked_constructors`).

**Text has two representations of one type, and every crossing goes through the declared unfold or refuses** (ruling `gunbc.design_ruling.text_crossings_go_through_the_unfold::text_crossings_go_through_the_unfold`). `v2.std.text` `String` is `FreeMonoid<Char>`; the kernel `String` is host text; neither is a nickname for the other. The only route between them is the Unicode scalar unfold, `gunbc.structural_realization_bindings` `literal_homomorphism_rows` `UnicodeScalarSequenceUnfold`. Type compatibility keys on the exact declaration a position resolves to, never its leaf name; the unfold is not a property of literals, so a non-literal value at a crossing takes the same route or refuses; and the untranslated crossings inside the emitted compiler are measured and dispositioned under `gunbc.rung_drop.text_boundary_identity_wall`, whose standing follows the measurement.

*Cite as* `gunbc.design_argument::closed_grounded_substrate`.

### Source prose

**Review rejects source comments and free prose in declarations. Each declaration may have one bounded, single-line name. Its other text must be program data or a reference that resolves.**

Reviewers follow each added string to the executing consumer whose behavior depends on its value. User-facing text, wire values, paths, identifiers and test fixtures have such consumers. A declaration, test or piece cited by another declaration needs a reference that resolves. A planning name fits on one line of at most 80 characters.

Delete commentary wherever it appears, including leading and inline `//`, unread string rows, lists of notes and explanatory record fields. Before removing a load-bearing rule, express it as a check or declare the dependency it describes.

*Cite as* `gunbc.design_argument::source_annotations`.

## Composition and execution

### Minimize the demand graph before materializing its answers

**A repeated computation is first evidence of authored duplication, then a question of whether any reuse obligation exists, then of whether a provider discharges it; a cache may discharge unavoidable recurrence, never excuse authored duplication.**

The order of questions, whose structural authority is `std.materialization_ladder`:

1. **Is the repetition authored duplication?** When several demands have a shared-state least common ancestor, carry, rewire or share the first value. Caching a later request only makes redundant work cheap and suppresses the signal that would rank it for deletion.
2. **Is there a reuse obligation at all?** One undeclared pure demand may recompute. Isolated consumers, declared replay, or unbounded future siblings instead create one reuse obligation at their least common visible ancestor.
3. **Does a provider discharge it?** One computation identity joins those demands to a provider whose scope reaches that ancestor, whose coverage includes the identity, whose key represents every declared input the result depends on, and whose retention spans the obligated lifetime; otherwise refuse with a typed cause.
4. **Only then, the realization.** Demand minimization decides whether another production may exist, and cache purity decides whether a materialized value denotes the same fact. After both hold, unavoidable recurrence may explicitly recompute below the cost floor, and a provider is an optimization only when serving from it costs less than recomputing. The demand graph establishes what is redundant, what may lawfully be shared and whether a provider discharges the demand; it does not by itself settle which realization is cheaper. That is a selection, made by its existing owner under a declared cost law (*Selection precedes convergence*), and it starts no measurement programme of its own.

*Cite as* `gunbc.design_argument::demand_before_materialization`.

### Selection precedes convergence

**Pareto assessment (std.pareto) computes the frontier, realization selection (std.decision) is the policy-bound choose-one that consumes it, and convergence (std.goal_assessment, ensure) neither enumerates candidates nor chooses policy.**

A convergence primitive (`std.goal_assessment`, `ensure`) assesses a caller-supplied goal against an independent observation, or decides Noop/Apply/Refuse over a caller-supplied requirement with independent readback. Choosing inside convergence is the conflation forbidden here; the selection authority sits before those folds, in `std.decision`.

**Pareto assessment is not realization selection.** `std.pareto` computes dominance and the frontier: axis identities rather than positions, per-axis orientation, interval readings, `Incomparable` distinct from `DominanceUndecided`, and refusal on missing or duplicated funded-axis readings. A front of two is not a winner. Realization selection is the policy-bound operation that produces one desired realization; it **consumes** `std.pareto` and must not redeclare its vocabulary — a second decision algebra is a fork.

The result is scoped, never `Optimal`: `SelectedWithin` binds a `SelectionReceipt` (subject, candidate-field identity and standing, constraint authority, funded axes, evidence snapshot, Pareto survivors, policy authority, selected identity). A change to any of those is a **different decision**, so a stale choice is detectable. The other outcomes:

- Unresolved evidence is `SelectionNeedsEvidence`.
- Two survivors without a policy is `SelectionNeedsPolicy`.
- A candidate violating a hard constraint is excluded *before* Pareto, never ranked.
- An incomplete subject — required (objective-term × decision-variable) cells are an identity join, and terms drop only with order preservation — refuses: absence is not irrelevance, and `SelectedWithin` may not mint over an incomplete closure.

Ranking work on a funded multi-axis field **is** this law applied to authorship. `std.decision` is consumed (`product.fleet_operating_point` `fleet_operating_point_selection`), so the decision domain of *Conformance* names it; that domain checks inhabitance only, and the hard laws above stay with this claim's reviewer. The convergence cycle after selection has its own conformance domain: observation, assessment, the decision over what was observed and readback each have a consumed home, while admission and actuation with uncertain completion stay a declared frontier whose named consumer is the deploy route; a receipt cannot substitute for readback, and an actuation return cannot mint convergence. The Google example's third stage is that cycle in miniature.

*Cite as* `gunbc.design_argument::selection_precedes_convergence`.

## Guarantees

### The guarantee ladder

**Every discovered error class sits on one ordered ladder (mitigatable, mechanically preventable, structurally guaranteed, structurally impossible) and climbs to its highest honest rung, with its ceiling and residual risk explicit.**

Safety is the reduction of the state space in which a program can silently do the wrong thing — not the presence of diagnostics or the absence of crashes. The rungs:

1. **mitigatable** — the failure occurs; harm is contained by total operations, typed outcomes, bounds, rollback, isolation.
2. **mechanically preventable** — a generated test, lens or gate reliably exposes and blocks it, but the invalid state remains writable and safety depends on that mechanism executing and staying enrolled.
3. **structurally guaranteed** — the source can still describe the invalid state, but no `Accepted` program contains it: the compiler derives a proof or refusal from modeled structure.
4. **structurally impossible** — the invalid state has no constructor in the canonical model.

Higher subsumes lower: construction over proof, proof over validation, validation over mitigation. **Silent wrongness is not a rung**: it is below the ladder and forbidden outright. Beside the ladder, deliberately not a fifth rung, is **outside the modeled guarantee** — external reality, undecidable properties, undeclared intent — observed, refused or mitigated at a declared boundary, never fabricated, so that not modeling something cannot masquerade as a weak implementation.

**Before writing a top-rung check, ask whether its RED is authorable.** A check whose forbidden state is expressible nowhere it runs is a decoration, green by construction and later cited as coverage. A state unrepresentable in the accepted corpus is often still writable as fixture source handed to the compiler, and then declining that red is specification-without-execution; where no harness can express it, the missing harness is the next-rung trigger.

Every class has an **attainable ceiling, derived rather than aspirational**: a decidable, fully modeled class may reach structural impossibility; a decidable class missing its authority is *Fail-closed*'s wall after grounding; a class blocked on a language capability names it as its trigger; an undecidable property remains a ratchet or validator; an external fact remains a boundary obligation. **Below ceiling is a correctness gap, never optional elegance.**

Four meta-obligations make the ladder operational:

1. **Rung honesty, at a declared subject grain.** The reported rung equals the rung established by executed evidence — a discriminating RED refused on the real acceptance path plus an accepted positive control. Source→interpretation, source→each emission target and carrier→carrier are separate paths, and a class's rung is the **minimum across its in-scope paths**. A type name, diagnostic variant, inert lens or plan establishes nothing. **Rung inflation** is worse than sitting low, because an inflated class never ranks for climbing.
2. **No untracked stall.** A class below ceiling names its next-rung trigger, separating *cannot climb further* from *can climb after one grounding* from *can climb now but unbuilt*. Only the first is permanent.
3. **No silent regression.** A rung may be lowered only by declaring previous rung, temporary rung, reason, the lost class and restoration trigger. The lost class is bounded by an exact selection rule with its scope and exclusions, at the grain of what is lost, and the trigger is sufficient for everything that rule selects; neither a count nor a hand-kept list is owed. **The trigger names the CAPABILITY restored**, because a drop is retired by its trigger and nothing else; a trigger naming an artifact states what the artifact must be sufficient for. The review tell is a grain mismatch between loss and trigger: plural loss with singular trigger, corpus loss with per-module trigger.
4. **Dissolution on climb — production handling only, never the evidence.** A climb deletes the lower-rung production machinery it obsoletes, but the discriminating RED and positive control **stay enrolled**; an expecting-red probe that greens when its wall lands becomes a permanent regression control.

At a service boundary rung honesty is commercial: an opaque dimension needs a falsifiable quality floor with a named consequence (billing, remedy or refusal), or the claim is marketing. Below-floor delivery refuses or discharges the remedy; materially different delivery is its own named, priced product; losing the ability to verify a floor is a declared drop that may force refusal and never licenses silent below-floor delivery.

A newly discovered error class — incident, review finding, runtime exception, falsifier divergence — that the change which found it does not close as a class files one row under `dag/gunbc/recurring_failure_mode/` (`gunbc.recurring_failure_mode`): invalid state, harm, distinguishing facts, rung found at, ceiling with reason, next trigger. A class is closed when the failure can no longer occur anywhere in the scope the change claims, sibling paths included, with a control that goes red if it returns; repairing the specimen that prompted the finding closes nothing. A class so closed owes no row: the repair and its control are the record. A later meeting with a known class is not appended as a sighting; it changes the row only when it changes what the row says: its scope, cause, control, owner, rung, ceiling or trigger. Declared drops are rostered in `gunbc.rung_drop`. The two are separate because they are appended separately, and this document names neither population so that an append never regenerates it.

**The floor first, the differentiator above it.** gunbc must hold the ordinary compiler floor — names resolve, applications bind in exact bijection, values inhabit declared types, fields exist, closed variants eliminate exhaustively — and no higher capability compensates a failure there. Above it, because the substrate carries causal, cardinality, algebraic, effect, ownership, cost and realization facts, the ladder reaches classes ordinary compilers leave to tests and postmortems: an empty collection into a nonempty consumer, recursion without descent proof, a non-idempotent effect under retry, a blown complexity bound, a realization that does not preserve behavior.

The promise is **not** that every property becomes impossible, but that every modeled class climbs to its highest honest rung with ceiling and residual risk explicit. The compiler does not invent intent, prove unmodeled reality or lift arbitrary predicates to proof, and a brand or `Validated<T>` is cosmetic until construction enforces it — the `UInt8` example is that limit in the corpus today. Climb plan: → [compiler-guarantee recovery gap analysis](docs/plans/compiler-guarantee-recovery-gap-analysis.md).

*Cite as* `gunbc.design_argument::guarantee_ladder`.

### Fail-closed

**A wrong answer is a loud, typed, located error, never a warning or a plausible fabrication; stronger than catching a wrong state is making it unwritable.**

Every path succeeds fully or fails with a typed, located diagnostic, and no plausible output is fabricated. Relax toward application-layer leniency only under protest, and lean to infra so others can build on your work. A check restating a constraint the model already carries is a second representation of it; the tell that validation stood where construction was available is that it can be satisfied by editing the *declaration* while the realization still lies.

Construction works only where membership is **decidable**, so every class is a *wall now* (decidable and grounded), a *wall after grounding* (decidable, awaiting its authority), or a *ratchet forever* (undecidable — optimality, by Rice). The word **never is the trap**: it lets a ratchet masquerade as a wall.

**Done means executed.** The deepest trap is **specification-without-execution**: a typecheck and a `.contains()` grep are not consumers. Done means a real consumer **green by execution** plus a discriminating input that goes red when the behavior is wrong. Fluent, type-checking, grep-passing output is exactly what looks finished without running.

**Evidence is a control that ran, not a receipt** (ruling `gunbc.design_ruling.records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14::records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14`). Where a claim of behaviour or of a guarantee is being accepted, evidence means a control: a discriminating red and its green that stay in the tree, together with the fact that they executed on the revision being judged and selected the subject they are about. A control that did not run, was skipped or selected nothing supports no acceptance. That fact is read from the run that already exists (a CI job, or an execution result a governed decision already consumes); it is not copied by hand into a transcript, a hash list or a ledger row, and a reviewer who doubts it reads or repeats the run. A reading (a count, a population, a before and after) is owed only where a named decision reads it. A grounded fact, a structural derivation and a selection's declared inputs remain evidence for the claims they bear on.

A test's oracle needs an independent referent. **A merge-blocking test may compare a live repository population to a numeric literal only when the literal is grounded in a controlled fixture, an external or versioned authority, an explicit policy budget, or a monotone debt contract over a closed, independently discovered universe checked at identity grain.** A count copied from the current tree is a change detector: if automating its update collapses the test to `measure() == measure()`, it checked nothing. Completeness is an identity join, not a count equality.

**Stop visibly; never conceal the deficit.** When the precise answer or the final construction is unavailable, stop visibly. Do not hide the deficit by widening, bypassing, or installing a second path; the concealment erases the only signal that the precise mechanism has a deficit. It takes four forms:

- **Runtime uncertainty → typed refusal.** Substituting the superset (rerun everything, scan all keys) is the *absorbing fallback*: it conflates ⊤-as-answer with ⊤-as-ignorance and its cost scales with the corpus rather than the change. A failure arm refuses, never widens, and every degradation is typed, located and countable. Not this pattern: an over-approximation computed *as* the answer (a conservative selection that keeps work because omitting it was not justified), or a loud, budget-bounded interim fallback landing with its dissolution trigger. Failing to compute the answer is a different outcome from computing a conservative one, and contradictory input facts may require refusal rather than more work.
- **A refusal that fires → the line stops.** A toggle that proceeds as if a refusal had not fired is an *escape hatch*. The discipline is the **factory model**: a deficit stops the line and is analyzed before restart; the only second mode is an audit replay that ledgers deficits and reports rather than greens.
- **An authoring obstacle → root cause.** Routing around a parse error you do not understand, or a check that will not green, is the *workaround*. The concealed deficit is usually in the language layer, so **noticing you are implementing a workaround IS the line-stop signal.**
- **A temporary deviation → operator approval outside the diff.** A dissolution condition describes how admitted debt ends; it does not authorize creating it. A scaffold's benefit is zero where the modeled path exists. → [scaffold admission doctrine](docs/plans/scaffold-admission-doctrine.md).

**A diff landing a silent widen, fabricated default, uncounted degradation or escape hatch is a hard reject.**

Distinct from these, because it crosses a principal boundary: moving deferred cost onto someone else — customers, employees, neighbors, future maintainers — is **externalization**. The honest arms are to absorb and reserve for the risk, or to expose the transfer as a separately named and priced contract; keeping the old name, price or contract while someone else bears the burden is **externalized degradation**.

*Cite as* `gunbc.design_argument::fail_closed`.

### A witness discriminates at one interface

**A witness establishes what one interface returns for supplied inputs, and every supplied boundary owes one inhabitance claim that still executes the real path.**

A claim's subject has a layer too. A witness's inputs are SUPPLIED VALUES at its boundary; deriving them re-executes production the claim is not about, once per claim — redundant work in a test. The tell: the claim's cost does not move when its assertions change. Reach is usually transitive (a fold over fifteen producers gives its claims their union), and its sharpest form is a production module importing `test.claim.*` (gunbc#11457, approved twice). Supply the values; never buy the reach with a debt row.

**The pairing obligation:** every supplied boundary owes ONE INHABITANCE CLAIM that the real producer emits the supplied shape on a bounded, representative real input, asserting the ROUTE and not only the answer, and SUPPLYING INPUTS MAY NEVER REMOVE THE LAST EXECUTION OF THE REAL PATH — deleting the integration must make a control fail. This proves that the real path inhabits the interface, not that every corpus member does; population coverage is a separate obligation when a cut needs it. A designed fixture can stay green after its world moves by reaching the same verdict another way; the inhabitance claim is what turns a supplied hypothesis into a reading.

*Cite as* `gunbc.design_argument::witness_one_interface`.

## Changing the system

### Conformance

**For every concept domain a change touches, the change inhabits the existing model or states why it diverges; an unstated divergence is the only red.**

A change touches concept domains — it caches, holds something exclusively, places work, restates an upstream fact — and for each the corpus already has a home module (ruling `gunbc.design_ruling.conformance_needs_attention::conformance_needs_attention`). The answer is three-valued:

- **Conforms.**
- **Diverges with a stated reason** — admitted, and often correct.
- **Diverges with no reason** — the only red, because an unstated divergence forks the authority and its author was the one person who could cheaply say whether it was intended.

A two-valued reading loses the middle and either blocks every deliberate departure or admits every accidental one.

A domain is added by adding a row with its home; the leasing row's authorization-pattern clause was added that way (ruling `gunbc.design_ruling.authorization_pattern_is_a_selection::authorization_pattern_is_a_selection`). A domain whose home does not yet exist is a modeling obligation, not a row; a home that does not resolve is a citation defect; a home that owns only part of the row's claimed scope is a scope mismatch on the row. *Single authority* keeps naming and citation, *Minimize redundancy* keeps copied work, and conformance owns *inhabitance*. Criterion keys are distinct (`gunbc.roadmap.roadmap_review_criteria` `review_criterion_identities_are_unique`) but not semantically exclusive, so two criteria may report one defect from two perspectives.

**On the ladder** a reviewer over a finished diff is *mitigation*. The climb: which domains a change touches is derivable before any worker runs — from the modules its plan imports and the vocabulary it introduces that a home already owns — so plan admission can name the homes in the brief and spawn only the reviewers the change reaches, leaving the roster as the safety net.

The domains, each with what it owns, its boundaries and its existing authorities, are modeled in `gunbc.design_argument` `conformance_domains`; `gunbc.roadmap.roadmap_review_criteria` derives one reviewer from each, and the roster is rendered under *Reference* below.

**One pattern binds every change, whatever domain it touches:** *Composition: model the causes, derive the consequences*. Its reviewer is never skipped, a stated reason does not excuse a consequence written by hand, and its approval must account for each answer the change specifies: what determines it, how the cases are told apart and what follows when a cause changes, or whose choice it is and over what scope. A change that specifies no answer says so (`gunbc.roadmap.roadmap_review_role` `review_account_of`).

*Cite as* `gunbc.design_argument::conformance`.

### Consumption

**Every declaration a change adds, and every dependency a system admits, is consumed by a named consumer over an executing route, or it is dangling, however well modeled.**

Conformance asks whether a change inhabits existing models; **consumption asks the converse of every model it adds** (ruling `gunbc.design_ruling.consumption_interrogated_separately::consumption_interrogated_separately`). A typecheck and a grep are not consumers, but folded into other questions that let a diff add a well-shaped type, a row and a witness that the row exists while nothing read the row. A declaration nothing consumes is redundant work in its purest form.

For each added declaration, **name the consumer** (fold, entry point, realization, emitted artifact) **and the executing route**, read at the final version after its merge with main; a declaration without one is dangling — the only red, however well modeled. **A shared base lands with its first real consumer**: a promised later one does not admit it, because only a consumer shows that the base fits (ruling `gunbc.design_ruling.new_code_lands_with_its_user_2026_12_31::new_code_lands_with_its_user_2026_12_31`). A correct, cited fact that fits its existing structure is admitted without a consumer, and a command run by hand names who runs it and for what. Tells: a `pub` declaration with no call site in the closure, a row no fold reads, a module nothing imports, a call the merge with main dropped, a witness asserting existence rather than exercising behavior, consumption claimed in the PR body but absent from the diff.

**The same law governs what a system runs on: a dependency is admitted by its consumer** (ruling `gunbc.design_ruling.dependencies_are_admitted_by_their_consumer::dependencies_are_admitted_by_their_consumer`). Everything a system relies on or leaves enabled — a library or upstream service, a grant, a daemon or open port, a kernel module, a firmware behaviour, an onboard device or link — is admitted for a named consumer, and everything else is **not admitted**: switched off where it can be, and named as residue where it cannot. An enabled dependency nothing uses is the dangling red at run time: it costs to run, widens the surface where harm hides, and makes its failure modes integration work nobody chose. *e.g.* srv1's BMC graphics link served nothing, yet the host hung while the board's firmware-first error handler was taking that link's errors; switching the link off needed no settled account of the hang, only the absence of a consumer. Admission is held at the grain where the consumer exists (a board-wide default, or one host's exception) and recorded where the consumer is, never as a hand-kept allowlist beside it. Enabling is its own act with its own evidence: expose the dependency to a deliberately diverse sample, model each interaction it reveals, and admit it only where it behaves; a new interaction narrows admission again rather than becoming tolerated noise. Switching off is not masking: removing a dependency removes its failure modes, while running it with its errors hidden is concealment. Enumerating what one unit carries is bring-up exploration bounded to that unit, not a census. A layer may sit below this posture today, as hardware does while its admission is unmodeled; that is a stated standing with a next trigger, never a permissive default, and each layer moves toward the narrowest set its consumers need as convergence matures.

**On the ladder** the reviewer is *mitigation*. A declaration's consumers are already a fact of the namespace tree, so the unconsumed set is derivable at ingestion. A plan shows the risk earlier: a new piece that creates modules and changes nothing that exists is refused (`gunbc.instruments.new_piece_goal_gate`). For the finished change this is the one criterion that reads a change from its consumers inward.

*Cite as* `gunbc.design_argument::consumption`.

### Replacement migrations cut over at the root

**When two structures answer one question and one is to disappear, the old authority ends in one motion at its root, and the new one never falls back to, resolves through or derives from it.**

Editing X leaf-upward keeps its root alive while every intermediate state becomes load-bearing, and a surviving X is an **attractor** whose vocabulary keeps shaping decisions premised on an assumption scheduled to die.

So the default is **delete-first**: uproot the root early, then fix forward minimally, solving each surfaced problem from first principles rather than restoring its old binding. **The deletion is an executing consumer check only over the population the run compiles**. Outside the v2 build (run by hand; `gunbc.emitted_subject_build_gate::emitted_subject_build_rows`, the closures of the entries those rows emit, so nearly every root is outside it) a dependent can stop resolving while every check passes, so **for a root outside that build, identify its consumers before you delete, and say what becomes of each one found** (start with `git grep` and source inspection to identify candidates; an empty text search is not proof that no semantic consumer exists). Report a concrete surviving dependency found that way; do not claim completeness, and do not hold the cut for a global inventory. What cannot break loudly is covered by a declared, bounded rung drop, never by silence. The same holds for references: a change that renames, moves or renumbers something moves every citation of it in the same change, comments included, so no stale reference is left behind.

Two carve-outs:

- **A gap-intolerant boundary keeps the staged form:** Y in shadow, then one transition that switches the root and deletes X.
- **Where no Y can hold the boundary, X stays frozen:** no new investment, no new rows on its growth surfaces.

**Atomic describes the authority transition, not the effort:** X's authority ends in one motion, Y never falls back to, resolves through or derives from X (X may serve as an offline differential oracle), and the minimum Y preserves every required refusal.

Frozen is the wrong state for a production-critical X whose replacement paused indefinitely, which is the v1 seed's situation: v1 admits planned improvements, fixes and v2 work — semantic changes included when that work needs them — a change is planned before it starts, and a feature for its own sake needs operator sign-off. The authority is `gunbc.v1.v1_maintenance_standing::v1_seed_standing`, which also records that an active-maintenance arm becomes absorbing if every proposal classifies as admissible, and that its vocabulary is enforced by review, not by a gate.

The full doctrine (operative loop, consumer-relative root, root-first cut search, terminal receipt): → [replacement migration doctrine](docs/plans/replacement-migration-doctrine.md).

*Cite as* `gunbc.design_argument::replacement_migration`.

### How to work

**Model by searching the concept graph before inventing vocabulary, spend no one's future time for present convenience, denominate the benefit as displaced cost, and choose and judge work by reasoning about what it derives and for whom, not by measuring it. The responsibility is shared by authors, reviewers and managers: once there is concrete evidence a premise is wrong, follow it far enough to correct it within your authority or put it in the hands of someone who can; preserving a sound design after understanding it is good work, and a number may confirm or refuse a design, never choose the fix. That responsibility is carried beside the claims it rests on, not restated by them: the plan whose premise the evidence disproves (`gunbc.design_argument::plans_are_intentions`), the boundary a repair must reach (`gunbc.design_argument::earliest_unjustified_boundary`), and the shared model a fix must generalize to (`gunbc.design_argument::continuous_generalization`).**

- **Model:** search the concept graph before inventing vocabulary; reuse through a declared relationship and introduce a new meaning only when its independent contract justifies it. An additional name must state whether it is a transparent reference, a restriction, a distinct identity or an independent fork, rather than leave that decision to its spelling. A finished stage is one fold (any residue is a named irreducible kernel or un-migrated modeling); model just-in-time and let the mark on the carrier be the authority, not a parallel ledger.
- **Intellectual sustainability:** do not spend future author, reviewer, operator or maintainer time for present convenience. Work expected to be thrown away is *presumed redundant*. The reviewer's test, whatever the author labelled: **will this artifact survive the terminal architecture substantially unchanged, and be consumed by it?** If not, presume scaffold and stop the merge; a missing dissolution condition makes that more severe, and adding one after review only makes the proposal eligible for a decision.
- **Tells, each a presumption:** a hand-authored workflow, deployment or migration script (out-of-band actuation); a second path beside a modeled route (parallel authority); bridge, shim, for now, temporary, until, later (deferred refactor); a model to be deleted whole when the real one lands; a hand-authored projection the model should generate; raw shell implementing semantics expressible in `.dag`; a broad wrapper around a type or modeling deficit; a condition whose terminal is rewrite this properly; a new artifact with no final consumer.
- **Rank on a funded multi-axis field** (*Selection precedes convergence*). A 5ms step gets no pass for not being the 80s one; it might be a 5ns step. Hence **bare minimum cost**: a proven cost-shape defect — a copied accumulator, a quadratic fold — is *always fixed*, regardless of realized n, because n is small here is not time-stable.
- **Denominate the benefit:** the deliverable is a *displaced cost* someone pays to remove; the lens or substrate is the mechanism. Priced in elegance, the work is unbounded — the purity trap, economic twin of the never-trap.
- **Minimize the whole relevant graph, not a projection of it** (ruling `gunbc.design_ruling.records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14::records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14`). Work begins with the complete dependency structure of the question being answered: its authorities, identities, producers, consumers, obligations and the relations among them. A change is justified by deriving the smallest structure that preserves every required meaning and serves every relevant consumer; a local improvement is not a global one until its effect on the containing graph is established. Whole means the full semantic reach of the question asked, not the repository: where that graph cannot be established completely, state the boundary of the claim instead of asserting minimality. A count, timing, average or other aggregate is a projection of that structure which has discarded its relationships. It may answer a declared quantitative question; it cannot say which dependency, producer, consumer or obligation should exist, so alone it never justifies a change to semantic structure or authority; a lawful quantitative selection between realizations stays with its owner. Work proceeds by removing unnecessary nodes, edges, derivations and competing authorities at their earliest unjustified boundary (*Chain re-derivation*), and its correctness is established by the resulting structure and discriminating controls, not by a report that a metric improved.
- **Consolidate and simplify; do not fork a concept to optimize it** (ruling `gunbc.design_ruling.records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14::records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14`). Separate independently meaningful concerns and compose them at their real dependencies. A concept has one semantic authority; splitting its implementation, representation or realization is admissible where that authority and its complete contract are preserved. Splitting one question into independently maintained answers merely so that each can be tuned is a fork, not progress, and where work is reasoned qualitatively that split is always available and never sustainable: consolidation and simplification are the only sustainable route. Net concepts must not grow by re-invention (*Minimize redundancy*). Reuse or generalize the existing authority where it can serve the new case, and introduce a distinct concern only where its independently governed meaning or obligation requires it; combining genuinely different meanings to have fewer concepts is as wrong as forking one. Ask what redundant authority, derivation or work the change removes, not how many concepts or files it eliminates.
- **Reason, do not measure** (ruling `gunbc.design_ruling.work_is_reasoned_from_first_principles_not_measured_2026_12_06::work_is_reasoned_from_first_principles_not_measured_2026_12_06`). Work is chosen, scoped and accepted by first-principles reasoning: what a computation derives, which consumer reads each part, what it re-derives that an earlier stage established, and where its derivation stops being justified. The evidence that work is done is structural (the computation, route or step no longer exists) plus executed controls showing every behaviour that must be preserved still holds. A timing, count, baseline or before-and-after reading is neither required nor accepted as the reason for a change; the repository is built for reasoning, and measurement-driven work clashes with it. Executed red and green controls are correctness evidence, not measurement, and stay required. A numeric limit that is itself the subject of a ruling, such as a CI time or memory budget, stands. What a change owes in place of a reading is its derivation, stated in the pull request: what the change computes, which consumer reads it, what no longer exists, and which control goes red if it is wrong. A row, receipt or count that no decision reads is dangling (*Consumption*) (ruling `gunbc.design_ruling.records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14::records_follow_unfinished_work_and_evidence_is_a_control_2026_12_14`): a reviewer treats it as a finding, and omitting it is never one.
- **Own a disproved premise:** the duty stated above falls on authors, reviewers and managers alike, and a premise the change itself shows wrong is a finding to carry, not an obstacle to route around. Its transactional tells: a brief forced through against the evidence the change itself contains; a repair chosen by one number on one axis; a fix at the named site when the contract failure is upstream, which is the chain re-derivation duty of `gunbc.design_argument::earliest_unjustified_boundary` rather than a restatement of it. Once the evidence disproves it, the premise is a revision of the plan that asserted it (`gunbc.design_argument::plans_are_intentions`) and a mismatch to carry to the shared model its consumers hold (`gunbc.design_argument::continuous_generalization`) -- not a number to tune.
- **Proportionate evidence; a bad process is worse than no process** (ruling `gunbc.design_ruling.bad_process_is_worse_than_no_process::bad_process_is_worse_than_no_process`). Make the invalid state unwritable where possible. Repository-wide census and audit machinery is not a prerequisite for ordinary development: the census work, census-conditioned review requirements and narrower audit instruments without a concrete retained consumer are retired, removal owes no replacement instrument, and lens support becoming available does not revive them. Start with bounded `git grep`, source inspection and focused tests of the changed behavior; a search states the revision, the declarations or paths searched and what remains unknown, and a negative match is not a semantic absence proof; a command transcript and totals are not owed. State material limitations without turning every unknown into a new gate: a missing global inventory is not, by itself, grounds to block a change, and a blocking review names a concrete correctness risk or an explicit requirement of the operation being changed. Where a change genuinely needs stronger evidence, seek the smallest evidence that resolves that question rather than reopening a corpus-wide measurement program. **Preserve semantics, not ceremony:** compiler correctness, runtime refusal behavior and necessary execution tests remain requirements, retiring a census does not declare its old coverage achieved, and a lens with no executing consumer is evidence, not enforcement. Runtime, memory and disruption count against the cost a check displaces.
- **Root-cause to the language layer** and fix related systems together; a local subsystem patch is the forked-logic trap (*Chain re-derivation*). *e.g.* one catamorphism `fold_node` serves every v2 stage, and #4699 dissolved much of `06_translate` by using it.

*Cite as* `gunbc.design_argument::how_to_work`.

### Chain re-derivation

**A defect is repaired at the earliest boundary of its producer-to-consumer slice whose derivation cannot be justified, and the links downstream of it are re-realized rather than patched.**

This is how the root-cause rule is discharged (ruling `gunbc.design_ruling.chain_re_derivation::chain_re_derivation`). A defect is observed at one link `c` of a dependency slice `a → b → c → d`. Patching `c` where it misbehaves, when the fault is upstream, encodes an undeclared fact about `a` or `b` — validation where construction was available, a second authority, redundant with the derivation it shadows — and the defect recurs at the next consumer of the same fact.

The method:

1. Identify the producer-to-consumer slice the defect sits in.
2. For each link, state what it means, what it may assume, and what its owning contract and every relevant consumer (`d` included) establish that it owes.
3. **Stop at the earliest boundary where the derivation cannot be justified** — a contract violated, missing, under-specified, duplicated, or insufficient for its consumer.
4. Repair there: declare the missing assumption on its owning carrier, consolidate duplicate answers, and delete work no admitted consumer demands. Work required by the interface, another consumer or a safety obligation is not redundant because one consumer ignores it.
5. Re-realize the downstream links rather than patching them; leave sound upstream links alone.
6. Confirm by execution that every behaviour the slice must preserve still holds; the derivation, not a measurement, justifies the repair.

If the earliest unjustified boundary is `c`, the local fix *is* the root-cause repair. *e.g.* resolve once rebuilt corpus-wide state per module, and the repair was upstream: one shared `ResolutionContext` per native ingest in `v2.compiler.compile`. By contrast, when the emitter's own tail-call lowering was the earliest unjustified boundary, the local repair was the right one.

**Reasoning chooses the repair, not measurement** (ruling `gunbc.design_ruling.work_is_reasoned_from_first_principles_not_measured_2026_12_06::work_is_reasoned_from_first_principles_not_measured_2026_12_06`). The derivation itself says where work is unjustified: before the repair it states which multiplicity collapses, which route disappears and which outputs stay equal, and executed controls confirm the outputs stay equal. A number underdetermines the chain. Targeting one axis (make resolve 10% faster) yields a cache, batch, pool or knob at the measured link that moves cost rather than removing it; such a mechanism is right only when derived from the demand graph, a complete identity and an admitted provider (`std.materialization_ladder`).

- **Owned components get opened.** An external upstream stays a black box with an honestly modeled contract; an owned component whose contract is missing, violated, duplicated or insufficient must be opened.
- **No level is presumed correct**, including the structure the slice sits in (*Epistemic humility* turned inward). Touching code is taking responsibility for it.
- **There are no special layers.** The seed, the emitter or a load-bearing stage raises the evidence bar for landing, not an exemption from the read.

The tells: a symptom-link fix with no statement of why that link is the earliest unjustified boundary; a guard for a state earlier links could have made unwritable; a second fix to one link in a short time; a percentage on one axis as justification; knowing *that* `c` is wrong without being able to say what `a` and `b` established — the line-stop. The class is `gunbc.recurring_failure_mode::symptom_link_patched_without_the_earliest_unjustified_boundary`.

*Cite as* `gunbc.design_argument::earliest_unjustified_boundary`.

### Root generalization

**When a new case seems to need new code, collect every sibling leaf of the same rule, generalize to the least general rule at the earliest unjustified boundary, and delete the leaves, so that a new ordinary case is data rather than control flow.**

Chain re-derivation fixes depth: it finds the earliest unjustified link of one slice. A rule repaired correctly at that link can still live in sibling leaves, and the repair then reaches one of them (ruling `gunbc.design_ruling.root_generalization_closes_breadth::root_generalization_closes_breadth`). Root generalization closes breadth, and its formal core is anti-unification, Plotkin's least general generalization (G. D. Plotkin, "A note on inductive generalization", Machine Intelligence 5, 1970): the most specific rule of which every observed case is an instance. A leaf that answers one case beside leaves that answer its siblings is a fork, consolidated later at the price of every leaf written in between.

1. **Detect.** A new case seems to need new code: is it another instance of what existing leaves already do? The trigger is the second local implementation of one rule.
2. **Collect** the known and discoverable sibling implementations of the rule, layer by layer: sibling arms, callers, helpers, v1 and v2, stages and targets. Start with cited grep and source inspection and state what was inspected; the fork list is a candidate set, not a mechanically complete census. State the unknowns; they are not a gate. Report a concrete surviving sibling when one is found, and never trigger an unbounded instrument to rule the rest out.
3. **Generalize** to the least general rule that covers them all, placed at the earliest unjustified boundary. Too general a rule forbids or admits what no leaf did (*Epistemic humility*).
4. **Delete the leaves** (*Replacement migrations cut over at the root*). A generalization beside surviving leaves is a second path.
5. **Repeat** while the generalizations themselves form a family.

Families that grew leaf by leaf: alias identity at type-compatibility call sites, per-trait bound pipelines, and qualified-call resolution; receipts and positive specimens are in the ruling and the reviewer brief. The seven submit deadlines in the Google example are a candidate family the same question applies to.

The vertical half is `gunbc.recurring_failure_mode::symptom_link_patched_without_the_earliest_unjustified_boundary`; the horizontal half is `gunbc.recurring_failure_mode::a_rule_is_applied_at_the_site_that_prompted_it_and_not_its_sibling`, whose recognition rule is addressed to the author, who stops when the prompting instance is fixed. So the same question is asked of the reviewer, for every domain, by this claim's review part. A repeated pattern is rejected until the author answers why it should not be generalized (*Conformance*, diverges with a stated reason) or that it should be but not now, naming the trigger and follow-up (*The guarantee ladder*, no untracked stall); the reviewer accepts or rejects that answer, and no answer is a reject.

*Cite as* `gunbc.design_argument::root_generalization`.

### Continuous generalization

**Reconciliation between a newcomer and an incumbent model is two-sided, and an integration concern a change has identified stays discoverable, with an explicit disposition, after the session that found it ends.**

Root generalization closes a family once its leaves are visible; continuous generalization keeps unfinished integration visible until it is closed (ruling `gunbc.design_ruling.continuous_generalization_is_two_sided::continuous_generalization_is_two_sided`). Use cases begin specific, and that is admitted; an individual change may leave integration unfinished.

**Reconciliation is two-sided.** A newcomer accounts for the incumbent's valid obligations, and the incumbent for the newcomer's valid requirements; neither has authority because it arrived first or is the current task. The new case is another instance of an existing rule, or exposes a missing dimension or mistaken assumption in it, or belongs to a genuinely different concept. Forcing it into a model that cannot express it (a sentinel value, flag or adapter branch) and bypassing a model that could (a second path) are both forks. Apply this through the affected dependency slice and its known sibling consumers, and generalize only as far as the combined requirements justify. Namespace views locate the work; **namespace ancestry does not determine semantic ownership.**

**A reconciliation left unfinished by its change is recorded, not remembered.** A fork or gap that the change which found it also closes, across the scope it claims and not only at the site that prompted it, owes no row. One that outlives the change lives in its existing owning record or in `gunbc.integration_concern`, which separates a suspected fork (two or more distinct authorities answering one question) from a suspected capability gap (one model that cannot express a concrete requirement), and an affected location from a semantic home. Recording neither satisfies an obligation nor authorizes a contract or safety deviation. A later meeting with a known concern adds no row, and changes the existing one only when it changes its scope, cause or disposition. A concern closes as integrated, with the integrated revision and the superseded declarations cited at the revision where they existed (so deletion does not break the record); as distinct, with a reason scoped to what was examined; or as withdrawn, with a reason. A completed work item, a merged abstraction or a shorter ledger is not evidence of integration.

Conformance stays three-valued; what is being done about an inadequate model is a concern's disposition, not a conformance answer. Concerns are read by relevance to a change — the modules it changes and the existing models it references — and browsed by subtree. Discovery is not exhaustive and nothing here is a census: a reviewer may require a disposition for a concern that was raised, never proof that nothing else was noticed.

*Cite as* `gunbc.design_argument::continuous_generalization`.

### Planning has one home

**A plan is a typed fact with one home: its `.dag` carrier in this repository is the only planning authority, every surface that shows a plan must render it rather than keep a copy, no build or generated output may depend on it, and a plan or planning store with no live consumer is deleted rather than kept.**

Every project's plan lives in this repository, and every other place that shows a plan is downstream of it (ruling `gunbc.design_ruling.planning_is_one_source_for_every_repo::planning_is_one_source_for_every_repo`). A planning rule is a design rule here because a plan forked across surfaces costs what any fork costs, and a plan that a build depends on makes every planning edit pay for a build. The section states obligations; what has been demonstrated, and what is still owed, is recorded by `gunbc.plans.read_set_convergence` P6 (acceptance by execution) and P7 (the remaining heal time), not claimed here.

- **One home.** A plan's authority is its `.dag` carrier under `gunbc.plans`; the work that realizes it (work items, their edges and item events) lives under `gunbc.roadmap` until its home is decided (*Plans are intentions*). A view such as the daily workspace or the control plane's dashboard renders them and keeps no plan of its own; another repository's plan, the private repository's or the control plane's, must name this repository's ids and never restate them. A second place that decides what is planned is a fork (*Single authority*).
- **Rendered on demand.** Plan markdown is a projection, written when it is read and not committed (ruling `gunbc.design_ruling.project_documentation_projections_are_not_checkout_artifacts::project_documentation_projections_are_not_checkout_artifacts`).
- **Not a dependency of any output.** No compiler build input and no generated product may depend on plan content, so a change that edits only plans invalidates neither the compiler nor any mirror. Shown by execution (P6): a plan-only change selected no mirror, and reused main's compiler once main's cache for its base existed. Not yet true: heal's scope step still reads and typechecks the whole pool, plans included, to find its dependency edges, and a change whose base cache is absent still pays a full build; P7 owns both.
- **Deleted when unread.** A plan, ledger or planning store that no live consumer reads is deleted, not kept beside its successor (*Consumption*); its history is the repository's. A planning fact the model already carries, such as a work item's retirement in the roadmap event log (`gunbc.roadmap.roadmap_event_log`), is not restated as a field on a plan row.

*Cite as* `gunbc.design_argument::planning_has_one_home`.

### Plans are intentions

**A plan states what the repository should become and why. Every change serves a piece. A piece is done only when an independent acceptor has tested the merged result against its fixed requirements and the event log records acceptance.**

The plan describes the intended result. How to achieve it remains a separate decision (ruling `gunbc.design_ruling.plans_are_intentions_and_realization_is_downstream::plans_are_intentions_and_realization_is_downstream`). Every change names a piece (ruling `gunbc.design_ruling.every_change_names_a_piece::every_change_names_a_piece`).

- **What a plan holds.** What the repository should become, why (the motivation and the cost it removes), and done-when: what will be true of the repository when it is achieved. Each done-when condition is assessable against the tree where it can be, and otherwise named as the operator's judgement, never presented as a check it is not (*Epistemic humility*). A plan holds its reasoning and cites its design evidence; it never holds the how: no phase list, item status or done mark.
- **Realization is downstream.** Work items, their order and their staffing are a selection made against the intention (*Selection precedes convergence*), and may be redrawn whenever the work is picked up without the plan changing. A work item names the intention it serves; the intention does not list its work items. An intention is achieved when its done-when holds on the repository, assessed against an independent observation, not when its work items are checked off.
- **A piece that would add hand-written Rust migrates its rule instead.** When shaping or splitting a piece that touches the seed, ask in order: can a deletion remove the need, can it wait for the native compiler, and is it a rule, a message or a test, which is authored in `.dag` and emitted where the seed must run it. Hand-written Rust remains only for the host or the interpreter's own internals, in a piece that also moves the rule it touches into `.dag` and names what deletes the Rust. The migration covers that rule and not the file around it, and code due for deletion is deleted, not ported. An urgent repair may land first, with a migration piece the operator approves (ruling `gunbc.design_ruling.new_hand_rust_is_an_occasion_to_migrate_its_rule_2026_12_27::new_hand_rust_is_an_occasion_to_migrate_its_rule_2026_12_27`).
- **Every PR names its work.** Use `Piece: <id>` for part of a piece and `Finishes: <id>` for completion. One PR may carry several pieces, and related small changes are bundled within reason. A new piece leads to a declared result. A repair is not a special case: it belongs under the piece it blocks. One that blocks nothing is not a piece; it is bundled with the work at hand, or recorded under `gunbc.recurring_failure_mode` or `gunbc.integration_concern` (ruling `gunbc.design_ruling.a_piece_serves_a_result_and_repairs_are_not_special_2026_12_30::a_piece_serves_a_result_and_repairs_are_not_special_2026_12_30`). Splitting work changes the plan and follows the same acceptance process (ruling `gunbc.design_ruling.a_split_is_a_planning_change::a_split_is_a_planning_change`). Starts depend on the depth of unaccepted work on a path to an active result (ruling `gunbc.design_ruling.dependency_depth_bounds_new_starts::dependency_depth_bounds_new_starts`).
- **Done requires acceptance.** Once all the piece's PRs have merged and one declared completion, a fresh independent acceptor judges it (ruling `gunbc.design_ruling.independent_acceptance_follows_the_last_merge::independent_acceptance_follows_the_last_merge`), the newest finished piece first (ruling `gunbc.design_ruling.the_newest_finished_piece_is_judged_first_2026_12_31::the_newest_finished_piece_is_judged_first_2026_12_31`). It sees only the fixed requirements, anonymous source trees and test facilities. It checks that required tests pass on main, fail without the change and prove the requested result. Only recorded acceptance counts. Operator approvals and inconclusive judgments go to the operator.
- **No schedule.** There is no schedule type, time-period record, forecast or synchronized today list; what to work on next is the operator's choice (ruling `gunbc.design_ruling.planning_scheduling_is_cut::planning_scheduling_is_cut`). Narrowed 2026-11-17 by (ruling `gunbc.design_ruling.effort_estimates_are_public_and_live_in_gunbc::effort_estimates_are_public_and_live_in_gunbc`): a dated effort estimate with a basis is the clock, not a schedule; it lives in gunbc.roadmap.roadmap_effort_estimate, appended and never edited, with overdue derived against the acceptance log and no date ever a dependency. An order or date field appears only when a named consumer decides something from it.
- **Execution and display.** Execution converges on fabric dispatch (`product.fabric`, `gunbc.compute`, `gunbc.fabric`) (ruling `gunbc.design_ruling.planning_execution_is_anchored_on_fabric::planning_execution_is_anchored_on_fabric`). A work item's lifecycle (claimed, released, accepted, retired) and its fabric execution are separate authorities joined by one binding, and in progress is derived from an active execution, never written. Any view of the work, the control plane's dashboard or a gunbc page, is a projection of plans, work items and both logs.
- **Where it stands.** The first intention written this way is `gunbc.plans.planning_consolidation`; the other plans still hold their how as prose until they are rewritten, and the realization home is not yet decided.

*Cite as* `gunbc.design_argument::plans_are_intentions`.

## The method applied to the compiler

### Self-hosting

**The compiler is an ordinary substrate fact written in itself; v2 must be better than the seed rather than resemble it, and because a wall is a row over a medium-agnostic substrate, language design opens up.**

The compiler is a pure transform, analyzable by its own lenses. The `.dag` graph is the truth and Rust is one realization — a seed that shrinks toward zero. v2 emits its own sources, proven **by execution**: the emitted module compiles and holds its own `.dag` contract on a discriminating corpus (ruling `gunbc.design_ruling.v2_better_than_the_seed::v2_better_than_the_seed`). The seed is a regression oracle, never a specification: a divergence is either a *v2 regression* (a defect) or a *seed defect* v2 does not carry forward and records as a correction. The seed reading something one way is evidence of what v2 must not lose, never by itself why v2 reads it that way — so neither a byte-identical fixed point nor behavioral equivalence is the goal; both would cement the seed's warts.

The seed shrinks across a **typed self-host frontier**: each module is *self-emitted* (green by execution) or *seed-retained*, and a retained module is a declared row with reason and migration trigger, never a silent escape hatch. Its tests are data; its ontology dissolves into `std/`.

Language design is normally locked by cost: a new check means owning a compiler fork, a new language means an adoption problem. Here a wall is a **row** (no fork), and because the substrate is medium-agnostic, that row applies *on top of an existing language* (no adoption): a domain's bug class can be made extinct in Rust or TypeScript without forking their compilers. It is sound exactly where ingest is lossless and fail-closed where it is not — any language, with a typed honesty boundary about where the wall holds. This is convention-to-necessity at the meta-level, bounded by decidability and by displaced cost, not elegance.

*Cite as* `gunbc.design_argument::self_hosting`.

## Reference: conformance domains

The roster *Conformance* reviews against, from `gunbc.design_argument` `conformance_domains`. Each domain states what part of a change it **owns**, a nearby responsibility it leaves to another **boundary**, and the **existing authorities** that already carry its model; a conforming change reuses or extends those rather than introducing a parallel representation.

### External facts

**Owns.** Facts governed by an independently versioned upstream: a specification, product, implementation, vendor, protocol, unit or tool. Each such upstream has its own extdeps module (gunbc.design_argument::external_upstreams).

**Boundary.** Product policy, observations this repository makes, dispatch among upstreams and coverage state belong to the consuming layer, never to extdeps.

**Existing authorities**

- **Upstream ownership** — what an external model may own
  - `extdeps.external_authority::ExternalModelScope`

### Materialization / realization

**Owns.** Faithfully storing and executing an admitted identity and result contract: completeness, readback, retention, transport, refusal and binding, with no substituting, truncating or bypassing the admitted key. Cache purity is one discriminator, not the whole domain.

**Boundary.** The key relation itself belongs to keys / hashing; this domain begins once the identity and contract are admitted.

**Existing authorities**

- **Materialization contract** — what is requested and what result is promised
  - `std.realization::Materialization`
  - `std.materialization_provider::ArtifactRequest`
- **Storage contract** — how admitted results are stored and read back
  - `std.artifact_store::ArtifactStore`
  - `std.cache_interface::StorageSurface`

### Leasing, locking, grants and privileged access

**Owns.** Exclusive or bounded use of a resource, and the authorization a privileged effect requires.

**Boundaries.**

- A slot whose generation line is an audit trail keeps it whole; a slot whose only fact is its head uses the distinct windowed operations, a separate contract rather than a mode.
- Which authorization pattern performs a privileged effect is a gunbc.design_argument::selection_precedes_convergence selection, not a call-site choice; the changed site executes the selection (a census of every current site is not required: retired by the 2026-10-30 process ruling, gunbc.design_ruling.bad_process_is_worse_than_no_process).

**Existing authorities**

- **Lease and exclusion** — time-bounded possession and atomic updates of shared state
  - `std.temporal_effect::HeldLease`
  - `std.durable_compare_and_set::CasExpectation`
  - `gunbc.durable_cas_file_store::file_compare_and_set_windowed`
  - `std.durable_exclusive_hold::DurableHoldState`
- **Grant and resource scope** — what may be used, by whom, under what authority
  - `std.scoped_authorization::ScopedAuthorization`
  - `std.effect_grant::Grant`
  - `std.resources::ResourceHandle`
- **Authorization-pattern selection** — chooses the admissible mechanism for an effect
  - `gunbc.auth.authorization_pattern_selection::select_authorization_pattern`
  - `gunbc.auth.access_token_source::select_access_token_source`
- **Recurring automated access** — workload identity and scoped secret access
  - `gunbc.auth.github_gcp_federation::github_wif_provider`
  - `gunbc.auth.gcp_secret_access::SecretAccessGrant`
- **One-off approved access** — requests, capabilities and redemption
  - `gunbc.auth.access_request::AccessRequest`
  - `gunbc.auth.approval_capability::ApprovalCapability`
  - `gunbc.auth.approval_device_redemption::redeem_device_over_store`
- **Approved-rule access** — an operator-approved ruling that admits a recurring, confined, reversible effect class
  - `gunbc.auth.approved_rule::ApprovedRule`

### Fabric / compute

**Owns.** Selection, allocation, placement and admission of compute resources. product.capacity and product.fabric are the shared authority, consumed by compute cells and by inference serving.

**Boundaries.**

- Compute cells and serving share the priced selection fold but not one occupancy model: a compute cell is stateless between grants and settles money, while a serving seat holds a loaded, quality-conditioned replica ([serving capacity home ruling](docs/plans/serving-capacity-home-ruling.md)).
- Whether a choice is attributable to its objective, constraints, candidates and evidence belongs to the decision / selection domain and std.decision; this row only checks that a resource choice reaches that authority with the work's declared objective rather than a local one.
- Buyer headroom (what a demand will pay minus a supplier's ask) is not margin: product.fabric.contention withdrew that reading, so a matching change may not book it as earned.

**Existing authorities**

- **Shared demand and supply selection** — what work needs and which supply serves it
  - `product.fabric.selection::select_supply`
  - `product.fabric.work::ExecutionRequirements`
  - `gunbc.compute.work_request::WorkOperation`
  - `product.fabric.contention::select_demand_for_offer`
  - `gunbc.ci.ci_runner_target::CiRunnerTarget`
- **Compute cells** — layout, reservation and admission
  - `gunbc.compute.work_provider_local::ComputeLayout`
  - `gunbc.fabric.fabric_control_plane::CellReservation`
  - `gunbc.fabric.fabric_executor_class::CapacityClassAdmission`
- **Seats and serving** — seat demand, grants and occupancy
  - `product.capacity.lease::LeaseGrant`
  - `product.capacity.pool_events::SeatRequest`
  - `gunbc.fabric.fabric_event_log::fabric_seat_acquire`
  - `gunbc.harness.harness_seat::harness_bind_seat`
  - `gunbc.serving.turn_admission::serving_group_admission`

### Decision / selection

**Owns.** A choice that stays attributable to its subject, candidate field, constraints, evidence and policy; this domain exposes accidental forks of that authority. Every use case that matches demand with supply or chooses how a demanded result is realized onboards here, through one interface rather than its own scoring: it supplies the required outcome, the owners' objectives and time valuations, the constraints and commitments, and each candidate's consequences as readings on declared axes, then realizes and reads back the selected plan. Fabric allocation, CI runner placement, compute sold beside internal work, standing buy orders matched against a scanned marketplace, eval realization, and the demand engine's own realization and materialization choices (execution grain and partition, fusion, batching, cache versus recompute, placement; gunbc.plans.demand_engine_program section 2.2 and M4) are named consumers. A rough estimate is an admitted reading with its standing, and improving it does not create a new choosing mechanism.

**Boundaries.**

- The hard selection laws stay with the selection-precedes-convergence reviewer.
- Goal assessment (std.goal_assessment) checks an already chosen state; it is a boundary of this domain, not a member.

**Existing authorities**

- **Decision subject, result and receipt** — what is decided and the record of the choice
  - `std.decision::DecisionSubject`
  - `std.decision::RealizationSelectionResult`
  - `std.decision::SelectionReceipt`
  - `std.decision::select_realization`
- **Pareto evidence** — axes, readings and dominance; a frontier, never a winner
  - `std.pareto::SelectionAxis`
  - `std.pareto::ParetoEntry`
  - `std.pareto::DominanceVerdict`

### Keys / hashing

**Owns.** The key relation: what is identified, in what scope, from what complete canonical preimage, under what equality and collision rules, and whether its declared inputs are complete.

**Boundaries.**

- Faithfully realizing an admitted identity belongs to materialization / realization.
- Demand identity and the dependency read set are a declared frontier, entering when M1 of `gunbc.plans.demand_engine_program` lands their carriers. The relation model is [keying-relation-design.md](docs/plans/keying-relation-design.md).

**Existing authorities**

- **Hash family and structural identity** — how a node's identity is computed
  - `std.content_hash::HashFamily`
  - `v2.std.node::content_hash`
- **Request, computation and occurrence identity** — the keys materialization and source graphs use
  - `std.materialization_provider::request_key`
  - `std.computation_identity::ComputationIdentity`
  - `std.occurrence_identity::OccurrenceIdAllocator`
- **Equality and cache admissibility** — whether a key type's equality may be relied on (instantiation-blind at this rung)
  - `std.algebra::algebra_profile_equality_extensional`
  - `extdeps.realization.cache_purity::CachePurityVerdict`

### Process observability / reporting

**Owns.** Process reports traceable to the facts and occurrences they describe: the owning domain establishes the fact, the observation model represents its occurrence, a renderer encodes it, and a bound effect delivers it.

**Boundaries.**

- Producing bytes is not delivery.
- A repository population measured at a revision stays with gunbc.repository_census_observation.

**Existing authorities**

- **Observation and recording** — the occurrence and its record
  - `std.observation::ObservationEvent`
  - `std.observation::RecordedObservation`
- **Presentation** — how an observation is shown
  - `std.observation::ObservationPresentation`
- **CI encoding** — the rendered CI line
  - `gunbc.observation_ci_render::ci_event_line`
  - `gunbc.observation_ci_render::ci_render_line`

### Cardinality / absence

**Owns.** Presence and absence, optional-layer nesting, collection emptiness and nonemptiness, and the preservation of these facts from source through typing, execution, realization and declared ingestion conversions. Cardinality belongs to a named position and measure within the value's structure. Operator rulings of 2026-10-13, applying to every layer: `gunbc.design_ruling.cardinality_one_concept`, `gunbc.design_ruling.dag_absence_is_one_meaning`, `gunbc.design_ruling.explicit_present_is_the_authoring_policy`, `gunbc.design_ruling.optional_sugar_is_declaration_bound`, `gunbc.design_ruling.nonemptiness_is_constructed_or_proved`, `gunbc.design_ruling.native_first_complete_cuts`.

**Boundaries.**

- Failure causes, search progress, policy states and independently governed upstream null or missing states retain their own meanings. Factor their optional parts without erasing those distinctions; classify by contract, not by a variant-name suffix.
- Conversion legality is gunbc.design_argument::closed_grounded_substrate's judgment. This domain checks inhabitance and preservation; target realization cannot authorize a conversion, and a stated departure does not waive another design obligation.
- Data cardinality is not evaluation multiplicity or a termination proof. The existing bound witnesses are not a claim that general collection-interval propagation or every acceptance path is implemented.

**Existing authorities**

- **Presence and sequences** — the canonical optional, possibly-empty sequence and nonempty sequence carriers
  - `std.optional::Optional`
  - `std.algebra::FreeMonoid`
  - `std.algebra::FreeSemigroup`
- **Optional-layer structure** — read and construct consecutive optional layers without collapsing their depth
  - `v2.std.optional_layers::type_node_occupancy_read`
  - `v2.std.optional_layers::wrap_type_node_occupancy`
- **Declared-type boundaries** — the existing producer-versus-declared-type inhabitance judgment
  - `v2.std.inhabitance::declared_type_inhabitance`
- **Natural bounds** — the existing natural-order witness from which its two bounds are read
  - `v2.std.cardinality::NatLeWitness`

### Phase admission

**Owns.** The admission of each compiler phase: a phase is a carrier type whose only constructor is the function that establishes it (the sole_constructor modifier), so the states are types and the transitions are the only constructors (gunbc.design_ruling.phase_admission_is_a_conformance_pattern, operator 2026-11-17). Evaluation and emission consume only the checked carrier.

**Boundaries.**

- What a phase establishes (its judgments) belongs to the phase's own module; this domain owns only that nothing bypasses its admission.
- Tooling may read partial analyses; a build may not.

**Existing authorities**

- **Sealed phase carriers** — the existing carriers with one constructor each
  - `v2.compiler.normalized_tree::NormalizedTree`
  - `v2.compiler.normalized_tree::CensusTree`
  - `v2.compiler.body_lowering_fold::BodyLoweredTree`
  - `v2.compiler.module_acquisition::HeldSourceRead`

### Invocation

**Owns.** How a command, workflow step or target producer requests evaluation of a declared .dag function: identifying the callable in the caller's source context, binding supplied arguments to the declaration's parameters, and declaring how the caller supplies inputs and how a returned value or a failure before any value exists is reported (gunbc.design_ruling.dag_invocation_is_one_conformance_pattern, operator 2026-11-26). gunbc run is the caller-specified form; every other spelling is a command binding, and an alias is a transparent reference only.

**Boundaries.**

- The declaration owns its parameter and return contract; the operation or producer owns the effects and evidence it promises.
- Faithful execution and receipt readback once a request is admitted belong to materialization / realization.
- A producer whose contract is evidence from a built process (native serve, native claim) is not a binding of this pattern; interpreted reads inside it are.
- Entry-path derivation applies to repository-owned bindings; direct run under caller-supplied roots may name an entry the repository layout gives no path.

**Existing authorities**

- **Callable identity and arguments** — the declaration a request names, its derived entry path, and the CLI argument boundary
  - `gunbc.ci.ci_run_step_target::GunbcRunStepTarget`
  - `gunbc.cli_invoke::NamedArgument`
- **Repository-owned command bindings** — build and converge derive their entry from the operation declaration, and the CliWireProgramProducer arm of TargetProducer renders a test target from its declaration
  - `gunbc.cli_dispatch_surface::CliBootstrapDagOperationBinding`
  - `gunbc.target_binding::TargetProducer`

### Convergence

**Owns.** Driving a subject toward a state chosen before convergence: the observation of the exact subject, the assessment against the chosen state, the decision over what was observed, the actuation, and the readback afterwards (gunbc.design_ruling.deployment_follows_the_convergence_pattern_2026_12_09, operator 2026-12-09). Deployment is the first binding: the srv1 lab and prod (instances-deploy-only-through-the-release-pair-route) and the remote-build hosts converge through one route, and fleet-convergence-census-closure lists the effect families still outside it.

**Boundaries.**

- Choosing the desired state belongs to decision / selection; this domain starts from a chosen state.
- Faithfully realizing an admitted artifact -- fetch, verify, place -- belongs to materialization / realization; leases, holds and grants used while acting belong to leasing / locking / grants.
- Admission and actuation with uncertain completion are a declared frontier: the apply side of HostEffectDomainProjection has no projection-routed consumer yet (gunbc.host_convergence_protocol host_effect_decide_apply_frontier). instances-deploy-only-through-the-release-pair-route is its named consumer. Until it lands, a reviewer asks that actuation be followed by an independent readback and does not ask for the projection-routed apply.
- What a convergence does when readback disagrees is a declared frontier: capturing the prior state before acting, a commit point after readback, and the failure disposition -- leave the subject refused, restore the prior state, or fix forward -- chosen by policy, with no rollback the default (gunbc.design_ruling.deploy_failure_disposition_is_policy_defaulting_to_no_rollback_2026_12_10). Rollback is modeled separately by five subjects today, and its shared home is roadmap node convergence-failure-disposition-is-policy.

**Existing authorities**

- **Observe and assess** — an independent observation of the subject, judged against a goal the observer cannot see
  - `std.goal_assessment::inspect_goal`
  - `std.goal_assessment::GoalAssessment`
- **Decide over what was observed** — Noop, Apply or Refuse from the requirement and the observed state
  - `gunbc.ensure::ensure_decide`
  - `std.upsert_decision::UpsertDecision`
- **Readback** — an effect counts as converged only through its independent readback
  - `std.realization_reconcile::ReconciledEffect`
  - `std.realization_reconcile::ConvergedEffect`
- **Host protocol and ordering** — the cycle projected onto one host effect domain, and the order of steps across members
  - `gunbc.host_convergence_protocol::HostEffectDomainProjection`
  - `gunbc.fleet.convergence_fold::ConvergenceStep`

## Reference: product names

Each product word is anchored on one declaration (`gunbc.product_names`), and means that declaration and nothing else; a word used for something its anchor does not cover is a nickname (`gunbc.design_argument::single_authority`). This roster is read, never extended by prose: a new word is a new row with an anchor that resolves.

| Word | Anchor | Is | Is not |
| --- | --- | --- | --- |
| factory | `gunbc.roadmap.roadmap_dogfood_route::DogfoodRouteReceipt` | The machine that lands and verifies work: harness, workers, CI, and the daily workspace. It is defined by one request crossing every stage of the dogfood route and coming back as a reviewed, published candidate; the receipt is its acceptance. | Not the daily workspace alone, not the fabric, and not the private control plane. |
| fabric | `product.fabric.selection::select_supply` | Compute placement on our own fleet: a demand matched with supply under a policy-bound selection, with seats, leases and cells (product.fabric, product.capacity, gunbc.fabric, gunbc.compute). | Not the belt that dispatches an attempt, not the harness that runs it, and not the fleet hardware itself. |
| harness | `gunbc.harness.harness_seat::harness_bind_seat` | A worker session bound to a seat, with its guidance, tools, checkpoints and alignment to the node it serves. | Not the dispatcher (the belt) and not the placement (the fabric). |
| belt | `gunbc.roadmap.roadmap_belt_actuate::belt_run_claim_through_compute` | The dispatch and attempt loop beside the daily workspace that runs a node's attempt, verifies and publishes it; it keeps attempt, lease and slot state of its own that gunbc.plans.planning_consolidation records as a duplicate of fabric's, to be deleted into fabric. | Not the fabric, and not the workspace page it serves. |
| daily workspace | `gunbc.roadmap.roadmap_page::roadmap_page` | The served page that shows nodes, dispatches, standings and acceptances; the operator's reading surface, also called the roadmap page. | Not the lab (an instance that serves it) and not the private session dashboard. |
| lab | `gunbc.live_deploy.release_binding::DeployedReleaseBinding` | The one running deployment of the daily workspace and belt on srv1, bound to the release it was built from; a place, not a program. | Not the workspace page itself and not a second workspace. |
| control plane | `gunbc.design_ruling.planning_execution_is_anchored_on_fabric::planning_execution_is_anchored_on_fabric` | The private repository's session dashboard (ctrl), where the operator reads work items today; by the 2026-11-11 ruling a side path that renders this repository's plans and is not the destination. | Not the daily workspace, not the factory, and never a second planning authority. |
| seed | `gunbc.v1.v1_maintenance_standing::v1_seed_standing` | The v1 compiler: the hand-maintained Rust that builds v2 today, maintenance-active and admitting planned improvements, fixes and v2 work under the December 2026 operator rulings; a feature for its own sake needs operator sign-off; a regression oracle. | Not a specification of v2, and not the native route. |
| native route | `gunbc.instrument_targets::v2_native_cli_entry` | The v2-emitted compiler, built from the seed's emission, judging sources itself; the route that becomes production by native-production-admission. | Not the seed interpreting v2 sources, and not a required CI job by itself. |
| floor | `gunbc.rung_drop.v1_required_lanes_withdrawn::v1_required_lanes_withdrawn` | The retired v1 required witness lane. Use gunbc test with explicit labels to request witnesses. | The current CI job roster and the set of available test labels are independent of that historical lane. |
| compute cell | `gunbc.compute.work_provider_local::ComputeLayout` | A stateless unit of compute the fabric lays out, reserves and admits; between grants it holds nothing and settles money. | Not a serving seat, which holds a loaded replica. |

## Reference: building and checks

The CI contract. This part is `gunbc.design_document::ci_contract_blocks`. From a bare clone, start at `gunbc.contributor_onboarding_path` (combined view: `gunbc.instruments.docs_projection_gate` `regen`): the walked path to a first landed change, the CLIs, local checks, hooks and regeneration, and a reading order for this document.

- **No check is required to merge** (ruling `gunbc.design_ruling.no_required_check_v2_bootstrap_runs_by_hand_2026_12_29::no_required_check_v2_bootstrap_runs_by_hand_2026_12_29`). `gunbc.witness.compiler_gate_workflow` emits `.github/workflows/witnesses.yml`, whose one job `v2-bootstrap` runs only when someone starts it. It builds the seed, then runs one `gunbc test <label>` step per row of `gunbc.emitted_subject_build_gate` `emitted_subject_build_rows` (today `//gunbc/instruments:self-host` and `//gunbc/instruments:v2-native-cli`): the seed emits a v2 closure, cargo builds it fresh, and the built binary runs against its controls. The factory's own merges wait for the heal check (`gunbc.roadmap.roadmap_factory_merge`).
- **Two jobs report generated-file drift and write nothing.** `gunbc.heal_workflow` runs on same-repository pull requests that touch the generation inputs and runs `gunbc.heal_check` `heal_check`: the compiler built from the head must emit exactly the stage0 mirrors it carries, and the seed-build artifacts' producers must produce exactly the bytes it carries (ruling `gunbc.design_ruling.heal_is_a_fixed_point_check_written_in_dag_2026_12_03::heal_is_a_fixed_point_check_written_in_dag_2026_12_03`). It holds read access only; the author repairs locally with `heal_repair`, and a fork pull request gets a notice. `gunbc.drift_watch_workflow` runs on a schedule, reads the default branch and fails with one typed, located finding per drifted workflow, githook, `.gitignore`, `.gitattributes` or fci1 context, each naming its remedy (`gunbc.tier_o_artifact_emit` `tier_o_artifacts`); it writes nothing. Neither refuses a merge; every other generated artifact is left to its author (`gunbc.rung_drop` `v1_required_lanes_withdrawn`); the two added jobs are recorded at (ruling `gunbc.design_ruling.regeneration_jobs_added_to_roster::regeneration_jobs_added_to_roster`).
- **The memory envelope is part of the verdict** (ruling `gunbc.design_ruling.memory_envelope_is_part_of_the_verdict::memory_envelope_is_part_of_the_verdict`). Each subject step refuses a run no cgroup `memory.max` bounds, prints a memory receipt at exit, and refuses on any OOM kill or any swap whatever the producer answered (`gunbc.host.memory_envelope`; slot shape `gunbc.runner.runner_slot_desired`). Three authorities, kept apart: the slot says what is admitted; the exit verdict reads the two terminal readings a swapless slot can produce; and liveness — a working set over memory.high can hold under the throttle below memory.max indefinitely, with no OOM kill and no swap — is observed while the run executes, from outside it (`gunbc.host.memory_stall_refusal` `supervised_subject_verdict`; class `gunbc.recurring_failure_mode::swap_zero_read_as_a_thrash_refusal`).
- **What no pull request is told.** Nothing in CI builds or runs v2, evaluates a witness, or runs clippy or the v1 unit tests on a change. The first loss is `gunbc.rung_drop` `v2_build_off_the_merge_path`; the rest is `gunbc.rung_drop` `v1_required_lanes_withdrawn`, whose trigger is the native compiler judging the population the drop declares. A new verdict joins as a row judged by a binary built from the seed's emission, never as a lane handing the corpus to the v1 interpreter.
- **The job roster and its budgets are closed to growth** (ruling `gunbc.design_ruling.job_roster_closed_to_growth::job_roster_closed_to_growth`) (ruling `gunbc.design_ruling.ci_job_budgets_closed_to_growth::ci_job_budgets_closed_to_growth`): adding a job needs operator sign-off, and the operator has banned any increase to a CI time or memory budget without their explicit sign-off or approval, and has stated that memory budgets are to be lowered, not raised. The second ruling row holds the operator's words and, labelled separately, the interim interpretation of what counts as a time-budget increase. The reasoning an author owes for a new job is stated at `witness_floor_lane_jobs`.
- **The required witness floor has been retired.** The operator admitted individual modules to that lane (ruling `gunbc.design_ruling.required_gate_rows_grow_by_operator_ruling::required_gate_rows_grow_by_operator_ruling`), including the two filesystem absence witnesses (ruling `gunbc.design_ruling.absence_class_witnesses_enrolled_by_operator_ruling::absence_class_witnesses_enrolled_by_operator_ruling`). Those rulings record past coverage. To check the witnesses today, run `gunbc test //test/claim/filesystem_read_outcome_witness:all` and `gunbc test //test/claim/filesystem_absence_establishment_witness:all`.
- **An instrument is a row, not a flag** (ruling `gunbc.design_ruling.instrument_is_a_row_not_a_flag::instrument_is_a_row_not_a_flag`). Investigation does not require one (see *Proportionate evidence* under the how-to-work claim). When a measurement warrants an instrument, a `gunbc test <label>` address is a row in `gunbc.instrument_targets` bound through `gunbc.target_binding` `TargetProducer`, never a flag on `claim_executor`. Exit 0 means the observation held, 1 that it did not, 2 that there was no observation (an unknown label refuses with 2). A new wide instrument must first name its real consumer, discriminator and acceptable cost; required completeness is never certified by grep.
- **Instrument measurements queue per dispatch, not one behind all** (ruling `gunbc.design_ruling.instrument_measurement_queues_run_in_parallel::instrument_measurement_queues_run_in_parallel`). `gunbc.instruments.instrument_dispatch_workflow` `instrument_dispatch_concurrency_group` keys the concurrency group on the dispatch ref plus the dispatch label, so unrelated measurements proceed at once while one measurement on one ref cannot run twice against itself; the queue is `max` and cancellation stays off, so a pending run is never dropped. Isolation between runs on the shared self-hosted pool is the SLOT's, not the queue's: `gunbc.runner.runner_slot_desired` declares the per-slot shape and `gunbc.host.memory_envelope` enforces it. That is what isolation means for an instrument run, not a claim that the live fleet carries it: live runner units drift from the declared shape (`gunbc.recurring_failure_mode::the_live_runner_unit_memory_shape_drifts_from_the_declared_slot`, whose next-rung trigger is a scheduled live read of every fleet slot refusing on drift), so until that trigger runs, parallel measurements rest on a declared authority that is not fully installed.
- **Claims run remotely; a refusal is the answer.** `gunbc test` sends hermetic `//test/claim` targets to a remote-build serving host, as `gunbc remote test` does (receipts in `.gunbc-remote-receipts/`), because a claim run charged to a session host starves every other session on it. There is no local fallback: a refusal (over the per-build grant, no host free, a corpus root the host does not read) is a finding to report verbatim with its receipt, never something to route around. `--local` runs here, and is for `--wet`/`--record` work (local already), a non-claim target (local already), or when the operator asks; CI (`GITHUB_ACTIONS=true`), served and deployed units (`GUNBC_WORKSPACE_ROOT`) and `GUNBC_TEST_ROUTE=local` also run here. The route is the seed's `test_route` in `src/v1/stage0/src/main.rs`.
- **A remote client is loaded only inside its local memory charge** (ruling `gunbc.design_ruling.remote_client_admission_is_a_host_memory_budget_2026_12_27::remote_client_admission_is_a_host_memory_budget_2026_12_27`). Limits are layers, each constraining what it owns: the serving hosts' seats bound remote work, and this layer bounds the memory loaded clients hold on the session host, because a client keeps its loaded program for its whole capacity wait. Before `gunbc remote compile|test` loads its program it is charged its footprint against the host's remote-client memory budget, in kernel `flock` units under `<git common dir>/gunbc-remote-client-slots` (`GUNBC_REMOTE_CLIENT_SLOT_DIR` overrides), so the budget spans a host's tmux agents and its session containers. The footprint follows the client's own load mode -- a stored program it loads, or a program it resolves in process -- and the budget and a headroom floor are derived from the host's installed memory; every figure and the decision are rows of `gunbc.compute.remote_client_admission`, projected into the seed. Waiters are served in arrival order: each draws a ticket from a monotonic sequence under the admission lock, and only the oldest live waiter is decided, so a younger one waits while any older one does however much is free, the head is held back only while its own footprint does not fit, and cheap clients never starve an expensive one; one request loads its program once and is charged once whatever its label count, the charge is held until its last label has finished and released on every way out of it, refusals and errors included, and a charge that must grow releases and re-registers at its own ticket in one step under the admission lock. Accounting the client cannot read refuses rather than counting as empty. A client that does not fit waits in a few MB and says so; a client whose need exceeds the host's whole budget can never be admitted and would hold every waiter behind it, so it refuses at once, naming its need and the budget; the kernel frees the charge when the process ends. Waiting is not a refusal and nothing runs locally instead. CI and served units are exempt. The admission is the seed's `remote_client_slots` in `src/v1/stage0/src/cli_run/`.

## Reference: ledgers

Recurring failure modes live one file per class under `dag/gunbc/recurring_failure_mode/` (`gunbc.recurring_failure_mode`), each with its recognition rule and receipts. They are a ledger, not a consequence, so they are not indexed here: an index in this file would regenerate it on every append.
