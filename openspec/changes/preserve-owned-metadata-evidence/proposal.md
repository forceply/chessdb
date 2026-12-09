# Canonical text facts across native logical conversion

## Why

A source field supplied through the canonical write API should retain its semantic value across a supported native conversion. Stored tags alone cannot satisfy typed consumers.

## What changes

Define the mapping for recognized canonical Source and Annotator metadata at the driver boundary. Establish one authority for typed values versus retained raw tags and specify what happens to absent, unsupported, undecodable and conflicting cases. Add one shared conformance fixture exercising writers and readers through a complete round trip.

## Impact

Independent review findings F11. This is a review-branch proposal for owner disposition. Status of implementation and hosted qualification is recorded in the review decision.
