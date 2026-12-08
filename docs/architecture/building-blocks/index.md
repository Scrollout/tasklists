# Building Block

* [api](api.md) - HTTP adapter and composition root of Tasklists, built as the `tasklists` binary.
* [Container image](image.md) - Multi-stage build of the `tasklists` binary and the built UI into one runtime image.
* [Database](database.md) - PostgreSQL schema, defined by forward-only migrations in the repository crate.
* [domain](domain.md) - Entities, value objects, invariants, and repository ports, pure and free of I/O.
* [features](features.md) - Tasklists use cases, one module per vertical slice, depending on the domain only.
* [repository](repository.md) - PostgreSQL adapters for the domain ports, the only crate that depends on `sqlx`.
* [testkit](testkit.md) - Test support only, with builders, generators, a fixed clock, and sequential IDs.
* [UI](ui.md) - Svelte application with pages and components that calls only the public API.
* [verus-trusted](verus-trusted.md) - Standard-library facts that the Verus proofs trust without proof, not linked into the product.

# Subdirectories

* [api](api/index.md) - The modules of the `api` crate at arc42 level 2.
* [domain](domain/index.md) - The modules of the `domain` crate at arc42 level 2.
* [repository](repository/index.md) - The modules of the `repository` crate at arc42 level 2.
