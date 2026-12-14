# Observer error contract accepted; ScidVault material recovery interim

Authority issue #4 and latest #48/#14 coordinator comments read. Shared candidate 827672554c46df2da1b967b107f2c70c6e13e6f3 remains unchanged, no production merge/publication or upstream pin adoption. Agent 1 has closed its hosted ARM correctness gate at 471b176b but enabled timing remains HOLD; coordinator has explicitly not accepted that diagnostic pin. Agent 3 storage/metadata work remains coordinator-owned.

## Native observer error contract closed

Exact harness b13a57df6faeadb7fef8270d2dc3eadd22d2e434, run 49364258543, job 151919451105 SUCCESS, artifact 16794804757. Two targeted tests passed (37 other tests filtered out): local policy gate and actual reached-corruption/stop/cancel contract. Pinned coordinator PlyByte 6be49702558bf1684db7be1684b02428dc7dc5e1 with disposable local patch, exact additive shared 0c993c1b63f74113b42f4362b8f23f91163e34bc. Verified inner native path's old/new visited endpoint counts and final truth, reached illegal moves vs irrelevant suffix after decision, ordinary/empty/null and custom start, cancellation polls and odd framing. No grant of full-stream certification; only checked-prefix semantics equivalent in tested cases. Do not misrepresent this targeted run as the full native suite; previous native library test run remains separate. Keep receipt and original artifact.

## Material dispatch at 100K

Harness 62bbc4c93d55bd08252631bb78d9803bc7bbfa71, run 49361544912, job 151909722687 SUCCESS, artifact 16796536163. All 12 cells paired parity: exact count/first/resumed page/sampled witnesses, same immutable SI5 payload, all four durable hashes (common PGN, SI5/SN5/SG5) passed. A/A2 published shared, B 8276725 shared, R B plus typed MaterialExistenceState dispatch inside disposable ScidVault 689aedfc2c05d72fe569c0195e309b586d9c8fd4. Decoder and validation scope unchanged. No production ScidVault source edit. 10 paired blocks.

| Mode / query | A ms | B ms | R ms | R vs B paired CI |
|---|---:|---:|---:|---|
| uncert material | 512.6535 | 511.3132 | 490.7312 | .9583–.9654 |
| cert material | 512.4659 | 513.0752 | 490.8016 | .9454–.9617 |
| uncert root | 380.2352 | 382.0522 | 369.0979 | .9639–.9746 |
| uncert e4 | 409.3625 | 410.5206 | 400.2026 | .9715–.9773 |
| uncert Boolean | 620.5896 | 437.4080 | 438.5594 | 1.0011–1.0062 |
| uncert fragment | 432.6545 | 426.1616 | 428.6879 | .9966–1.0086 |
| uncert mirror | 667.8103 | 522.4651 | 540.2929 | 1.0269–1.0365 |
| cert root | 1.0786 | 1.1102 | 1.0085 | .8757–.9486 |
| cert e4 | 25.2944 | 25.4160 | 25.0855 | .9771–.9949 |
| cert Boolean | 622.6507 | 437.1496 | 439.1915 | .9991–1.0076 |
| cert fragment | 432.7124 | 425.9241 | 428.2750 | 1.0017–1.0076 |
| cert mirror | 668.1383 | 521.2857 | 538.5522 | 1.0288–1.0391 |

R material relative to published A -4.28% uncertified, -4.23% certified. R vs B -4.03% and -4.34% respectively; confidence intervals adverse to null improvement excluded. Non-target mirror R vs B +3.41% and +3.31% with adverse CIs, though R remains ~19% faster than published baseline. Small other adverse B-to-R cells preserved. The original million material regression is not reproduced by B at 100K (material B vs A -0.26% uncert, +0.12% cert). Thus this experiment is promising but DOES NOT close the million regression yet, and it introduces a measurable trade-off vs the consolidated candidate. Code layout may contribute to non-target changes but not demonstrated. Retain conditional adapter evidence; no further layout variants before actual 1M result and independent coordinator disposition. Full raw row summary archived.

## Remaining exact gates

- 49363170349 rich driver-local observer comparison still paired timing; both source alternatives built, independent error contract now passed. Keep exact public-gate candidate and additive source separated until decision.
- 49361544912 million job 151909723548 still paired benchmark.
- 49361886886 million complete ordered ID job 151910962359 still physical corpus production. This is a separate full-membership gate, not infer success from earlier million count/page/sampled-witness run.
- Final freeze and independent acceptance: no new upstream promotion while #48 enabled gate HOLD. If local gate qualifies, prefer additive shared 0c993c1 and local adapter as smallest shared API; final exact-source evidence must be reconciled, not transfer ARM or native parity automatically from 8276725.

No new architecture, duplicated benchmark or production change dispatched in this continuation. Archive results and communicate measured trade-off before final selection. Publication HOLD.
