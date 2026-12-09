# Portable capability preflight and visitor failures

## Why

Third-party callers need an authoritative answer when they request a specific annotation inventory, and a destination visitor may fail with its own error.

## What changes

Keep the generic predicate hook for queries with no requested inventory. For an explicit inventory, call the predicate-and-inventory hook on each leaf during preflight. Give BorrowedVariations an independent visitor type using the existing VisitError carrier. The implementation track already contains both changes. This proposal records the independent acceptance criteria.

## Impact

Independent review findings F01 and F03. This is a review-branch proposal for owner disposition. Status of implementation and hosted qualification is recorded in the review decision.
