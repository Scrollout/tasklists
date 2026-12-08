# Deployment Node

* [CI image job](ci-image-job.md) - Gate 6 builds the API image once on a CI runner.
* [CI runner](ci-runner.md) - Each CI gate runs as a parallel job on a hosted Ubuntu runner.
* [Compose service api](api-service.md) - The `api` service runs the Tasklists image as a hardened container.
* [Compose service api-contract](api-contract-service.md) - The `api-contract` service runs the `api` image with a raised write limit.
* [Compose service api-test](api-test-service.md) - The `api-test` service runs the `api` image for end-to-end and load tests.
* [Compose service contract](contract-service.md) - The `contract` service runs Schemathesis against `api-contract` to check the API against the OpenAPI file.
* [Compose service db](db-service.md) - The `db` service runs PostgreSQL as a hardened container with a named data volume.
* [Compose service k6](k6-service.md) - The `k6` service runs the load tests against `api-test` and reads the internal metrics listener.
* [Compose service seed](seed-service.md) - The `seed` service is a one-shot container that loads demo data into the database.
* [Compose service tlc](tlc-service.md) - The `tlc` service runs the TLA+ model checker in a Java container.
* [Container registry](container-registry.md) - The GitHub container registry `ghcr.io` stores the image of each CI run.
* [Image build stages](image-build-stages.md) - The `Dockerfile` builds the UI and the static Rust binary in separate stages.
* [Image runtime stage](image-runtime-stage.md) - The last `Dockerfile` stage is a distroless non-root image.
