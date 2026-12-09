# Coordinated archive and performance acceptance

## Why

Shipping users consume registry-selected archives and existing files on more than one CPU family. Successful workspace jobs cover only part of that surface.

## What changes

Adopt the existing qualify-versioned-release-archives work for package versions and installation. Add a coordinated evidence manifest linking each package hash, selected driver revision, actual registry dependency graph, physical compatibility, both historical/fresh performance arms, original/previous baselines and supported CPU classes.

## Impact

Independent review findings F02, F05, F06, F07, F08 and F10. This is a review-branch proposal for owner disposition. Status of implementation and hosted qualification is recorded in the review decision.
