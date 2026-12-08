# Risk

* [CI budget baseline not confirmed (T152)](ci-baseline-unconfirmed.md) - The CI budget baseline was verified locally only, and open task T152 waits for a repository remote.
* [Graph viewer loads CDN scripts without integrity](graph-viewer-cdn.md) - The graph viewer page loads two scripts from a CDN without integrity attributes, and research R7 records the risk.
* [Image size not compared with main](image-size-not-compared.md) - The perf gate does not compare the API image size with the main baseline, so a size regression within budget passes CI.
* [Rules not proved: database behavior](trusted-database-behavior.md) - The proofs assume that PostgreSQL row locks order concurrent status changes and adds, and the trusted list records this as not proved.
* [Rules not proved: HTTP layer](trusted-http-layer.md) - The proofs assume that the HTTP layer maps domain results to status codes and guards static paths as the trusted list states.
* [Rules not proved: I/O and SQL](trusted-io-and-sql.md) - The proofs assume that SQL row mapping, read order, and file system path rejection behave as the trusted list states.
* [Rules not proved: library facts and trusted code](trusted-library-and-code.md) - The proofs assume library facts and trusted code that carry no Verus statement, and the trusted list records them as not proved.
* [Rules not proved: tool trust](trusted-tools.md) - The proofs assume that Verus, Z3, and the `vstd` library check proofs correctly, and the trusted list records this as not proved.
* [Rules not proved: UI](trusted-ui.md) - The proofs assume that the browser shows the current status and the notices that the trusted list names.
* [Some dependency findings not gated (T173)](dependency-findings-not-gated.md) - Medium and low dependency findings are not gated in CI, and open task T173 records the check as open.
* [TLS termination open (T142)](tls-termination-open.md) - TLS termination in front of the API is not done, and open task T142 records it as deferred to deployment.
