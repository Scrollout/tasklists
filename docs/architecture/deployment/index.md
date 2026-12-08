# Deployment Node

* [CI image job](ci-image-job.md) - Gate 6 builds the API image once on a CI runner, checks it, and hands it to gates 7 to 9 by digest.
* [CI runner](ci-runner.md) - Each gate of the CI workflow runs as a parallel job on a hosted Ubuntu runner and calls the same `just` recipe as a local run.
* [Compose service api](api-service.md) - The `api` service of `compose.yaml` runs the Tasklists image as a hardened container that serves the API and the UI.
* [Compose service api-contract](api-contract-service.md) - The `api-contract` service runs the same image as `api` with a raised write limit so that contract tests do not hit the rate limit.
* [Compose service api-test](api-test-service.md) - The `api-test` service runs the same image as `api` for end-to-end and load tests, with its own rate limit client header.
* [Compose service contract](contract-service.md) - The `contract` service runs Schemathesis against `api-contract` to check the API against the OpenAPI file.
* [Compose service db](db-service.md) - The `db` service of `compose.yaml` runs PostgreSQL as a hardened container with a named data volume.
* [Compose service k6](k6-service.md) - The `k6` service runs the load tests against `api-test` and reads the internal metrics listener.
* [Compose service seed](seed-service.md) - The `seed` service is a one-shot container that loads demo data into the database in the `dev` profile.
* [Compose service tlc](tlc-service.md) - The `tlc` service runs the TLA+ model checker in a hardened Java container in the `tlc` profile.
* [Container registry](container-registry.md) - The GitHub container registry `ghcr.io` stores the image of each CI run under a tag of the git commit.
* [Image build stages](image-build-stages.md) - The `Dockerfile` builds the UI and the static Rust binary in separate stages on the build host.
* [Image runtime stage](image-runtime-stage.md) - The last `Dockerfile` stage is a distroless non-root image that holds only the `tasklists` binary and the built UI.
