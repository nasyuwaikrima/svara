# Native Svara Core (Contract Notes)

This folder contains native-core contract notes.

- For implemented 0.13.0 behavior, prefer:
  - [../syntax.md](../syntax.md)
  - [../types.md](../types.md)
  - [../stdlib.md](../stdlib.md)
  - [../compiler.md](../compiler.md)
  - [../diagnostics.md](../diagnostics.md)
  - [../stability.md](../stability.md)
- [svara-core.md](svara-core.md) summarizes the current implemented language contract.
- [bootstrap.md](bootstrap.md) and [freeze.md](freeze.md) describe bootstrap/freeze policy and current hashes.

The Svara-native compiler is self-hosted (`compiler/main.svr` + `compiler/modules/*`) and bootstrapped from `seed/svarac` with its digest recorded in `seed/SHA256`.
