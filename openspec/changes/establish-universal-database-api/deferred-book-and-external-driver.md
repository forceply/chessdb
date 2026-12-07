# Deferred book interoperability and independent SCID feedback

Owner decision: do not implement opening-book or repertoire support in this
change. Consider a separate ChessBook (`chessbook`) crate later, subject to
availability and a dedicated architectural study. No package reservation,
publication, or additional dependency is authorized. See
opening-profile-boundary.md for the distinction from exact game exploration.

Before API freeze, obtain independent research from a prospective SCID
implementor: actual format generations, permissive implementation inventory,
licensing, native storage/decoding/search, feasibility of a Rust driver and
existing application adoption. Require concrete, severity-ranked ChessDB API
findings with source references, implementation alternatives and performance
implications. Driver implementation itself is deferred.

The independent SCID research can proceed before the final architectural
review. Evaluate substantive external feedback on the implementation candidate,
record accept/reject rationale, and requalify any API changes. Do not require a
new driver to emulate capabilities it cannot provide. Do not expand the
shared API simply because a proprietary driver has a specialized feature.
