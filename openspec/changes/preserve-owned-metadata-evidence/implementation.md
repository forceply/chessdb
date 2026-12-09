# Implementation disposition

Accept F11 without introducing a second metadata authority or mandatory shared
executor. Source and Annotator are canonical owned fields; raw tags must not
substitute for them. Empty text is Missing. Recognized undecodable text remains
Undecodable (with evidence) or fails the projection explicitly. A header-only
driver can continue reporting Unsupported when it cannot evaluate body tags.
The SCID reader recognizes ASCII-case-insensitive names, rejects duplicates,
preserves undecodable bytes in scoped provenance and consumes recognized tags
from the arbitrary extra-tag map. The writer accepts legacy raw-only input,
canonicalizes names, rejects dual authorities and rejects undecodable loss.
No storage-format, serialized-layout or production execution changes in
ChessDB; shared golden conformance utility only. Other drivers remain subject
to independent owned projection review. No release approved by this change.
