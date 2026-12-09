# Native fragment layout and bounded conversion scheduling

## Why

The portable fragment describes desired board semantics. Its current native lane representation and a particular driver's conversion chunk schedule have distinct owners.

## What changes

Keep lane indices and packed masks inside the consuming native index. Calculate conversion ranges from the next admitted ordinal. Preserve canonical legality, truth, resource limits and ordering. Implementation proposals and source fixes already exist; this document defines the review evidence for them.

## Impact

Independent review findings F04 and F09. This is a review-branch proposal for owner disposition. Status of implementation and hosted qualification is recorded in the review decision.
