# Contributing to ChessDB

Contributions to shared chess database semantics and reusable native
execution are welcome. Discuss a new predicate, capability or behavior
in an issue/OpenSpec proposal before changing the common interface.
Describe the intended semantics, independent correctness oracle, edge
cases, bounds and consumer migration. Backend storage changes belong
in the backend repository.

Use small attributable commits; include tests and documentation. Run
the commands in the README and ensure both native consumer checks pass.
Benchmark hot-path changes with equivalent membership, projection and
workloads. Do not copy incompatible licensed code or publish private
databases. By contributing you agree that your contributions are
licensed under this project's MIT license.

See [AGENTS.md](AGENTS.md), [docs/backend-integration.md](docs/backend-integration.md)
and [docs/releasing.md](docs/releasing.md).
