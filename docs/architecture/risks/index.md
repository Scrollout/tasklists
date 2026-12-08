# Risk

* [CI budget baseline not confirmed (T152)](ci-baseline-unconfirmed.md) - Open task T152 waits for a repository remote to confirm the CI baseline.
* [Graph viewer loads CDN scripts without integrity](graph-viewer-cdn.md) - The graph viewer page loads two CDN scripts without integrity attributes.
* [Image size not compared with main](image-size-not-compared.md) - The perf gate does not compare the API image size with main.
* [Rules not proved: database behavior](trusted-database-behavior.md) - The proofs assume PostgreSQL row locks order concurrent status changes and adds.
* [Rules not proved: HTTP layer](trusted-http-layer.md) - The proofs assume the HTTP layer maps results and guards static paths.
* [Rules not proved: I/O and SQL](trusted-io-and-sql.md) - The proofs assume SQL row mapping, read order, and path rejection are correct.
* [Rules not proved: library facts and trusted code](trusted-library-and-code.md) - The proofs assume library facts and trusted code with no Verus statement.
* [Rules not proved: tool trust](trusted-tools.md) - The proofs assume that Verus, Z3, and `vstd` check proofs correctly.
* [Rules not proved: UI](trusted-ui.md) - The proofs assume the browser shows the current status and notices.
* [Some dependency findings not gated (T173)](dependency-findings-not-gated.md) - Medium and low dependency findings are not gated in CI.
* [TLS termination open (T142)](tls-termination-open.md) - TLS termination in front of the API is deferred to deployment.
