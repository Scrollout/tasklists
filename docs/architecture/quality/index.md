# Quality Scenario

* [Accessibility](accessibility-wcag.md) - The UI meets the WCAG level that the Standards name.
* [API idle memory](idle-memory.md) - The API process stays within the idle memory budget after a fresh start.
* [API latency](api-latency.md) - The API answers a mixed read and write load within the latency budget.
* [API memory under load](load-memory.md) - The API process stays within the memory budget under the k6 load test.
* [API start to ready](start-ready.md) - The API becomes ready within the start budget of Principle VII after its process starts.
* [Database memory limit](database-memory.md) - The PostgreSQL container runs within the memory limit that Principle VII sets.
* [Dependency freshness](dependency-freshness.md) - Vulnerable dependencies get fixed within the time frames that `SECURITY.md` sets by severity.
* [Image size](image-size.md) - The API container image stays within the size budget that Principle VII sets.
* [Line coverage](line-coverage.md) - Line coverage stays at or above the thresholds of Principle III.
* [Mutation score](mutation-score.md) - The mutation score of domain stays at or above the threshold of Principle III.
* [No performance regression](performance-regression.md) - A metric regression against the `main` baseline fails CI.
* [Security level and headers](security-asvs.md) - The system meets the OWASP ASVS level, with a body limit and security headers.
* [UI initial JavaScript size](ui-javascript-size.md) - The initial JavaScript of the UI stays within the gzip size budget of Principle VII.
* [UI Lighthouse performance score](lighthouse-score.md) - The UI reaches the Lighthouse performance score that Principle VII sets.
