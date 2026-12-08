# Owner-mandated independent API design gate

Status: **not ready for review; not frozen**. The owner requests independent
architectural evaluation and a proper discussion before accepting the final
universal API. Implementation and experiments may continue on isolated branches.
Do not merge to production, publish, tag, or archive the change based on this
document. A passing test suite or a reviewer endorsement alone is not approval.

## When to issue the review assignment

The implementation coordinator must first provide an exact, coherent provisional
API candidate, not illustrative signatures or an aspirational design. Prepare:

- Exact commits, resolved dependency graph, public API manifest by feature,
  public consumer surface versus driver SPI, proposed versions and evolution rules.
- Source ownership and disposition ledger, including actual callers and rationale
  for retained driver-specific functions, rejected unification and deliberate
  breaking changes. Reconcile compiler-visible items, not only lexical functions.
- Compiling examples of an external minimal driver, CBVault, PlyByte, generic
  consumers and operation-boundary runtime selection. Include at least one
  independent physical representation and sparse identities.
- Capability/profile matrix including partial support, inventory, unsupported
  behavior, extension versions/schema negotiation, complete query-tree validation
  and cursor identity. Distinguish advertised, implemented and qualified support.
- Concrete native call paths, borrow/scratch lifetimes, allocations, copies,
  replay, indexing and transaction boundaries. Show what each library can do
  better than the common minimum without losing its native strengths.
- Baseline and provisional candidate correctness, serialization and physical
  compatibility, paired A/A and A/B/C/D performance receipts, limitations and
  reproduction commands. Identify missing measurements as missing, not passes.
- Real consumer evidence from PlyBridge and isolated BlindBase GUI/MCP use cases,
  including direct logical transfer, opening explorer, advanced search,
  cancellation and committed-prefix durability.

The coordinator sends the owner a standalone reviewer prompt referencing the
exact immutable candidate and evidence. Do not send an agent a moving branch
as the sole source of truth. Review can explicitly reject the candidate.

## Questions the independent reviewer must answer

1. Does ChessDB have independent product value for a developer with no CBVault
   or PlyByte dependency? Is the minimum useful, small and implementable?
2. Is each domain type genuinely canonical, with a single semantic owner,
   and are missing, unknown, unsupported, corrupt and projected facts distinct?
3. Does the split between stable consumer API, optional profiles and driver SPI
   maximize native capability rather than impose a lowest-common-denominator
   abstraction? Are capabilities discoverable before use and fail-closed?
4. Are session lifetimes, consistency, cancellation, scratch/borrowed views,
   record identities and cursor binding honest for independent engines,
   mapped foreign files, transactional stores and future remote engines?
5. Can third-party extensions evolve independently without schema ambiguity,
   implicit execution, per-record erasure, unsupported-query fallback or
   requiring ChessDB releases? Can standard profiles evolve additively?
6. Can a consumer use generic read/search/write/stream code without wrappers,
   duplicate type families or PGN as an internal interchange? Can a native
   driver retain its richer API, loss receipts, native indexes and raw facts?
7. Independently inspect code and reproduce critical tests and paired benchmarks.
   Reproduce all qualification on GitHub-hosted CI, not aiserver. Challenge benchmark equivalence, noise, sample selection, allocation counts,
   platform coverage and omitted scenarios. Distinguish observed evidence from
   conclusions. No reproducible regression is acceptable.
8. Identify overdesign, missing capabilities, leakage of proprietary formats,
   naming and documentation problems, accidental dependencies, coherence
   restrictions and semver hazards. Compare concrete alternatives and costs.

## Discussion protocol and closure

Reviewer works independently, on read-only snapshots or isolated worktrees.
Return a severity-ranked finding ledger with exact paths/lines, reproducible
evidence, affected consumers/drivers, alternatives, and a recommendation for
each issue. Do not modify the candidate or approve publication. Explicitly list
what was not tested. Return an overall verdict: reject, revise, or recommend
acceptance subject to stated qualification gates.

The implementation coordinator responds item by item: agree, disagree with
evidence, or request clarification; propose concrete edits and requalification.
The owner adjudicates unresolved architectural tradeoffs. Changes that affect
public signatures, semantics or native execution get a new immutable candidate
and focused re-review. Close the design gate only with owner approval and
recorded dispositions, then complete release qualification on that exact
coordinated candidate. Performance and correctness gates remain mandatory
regardless of the design verdict.
