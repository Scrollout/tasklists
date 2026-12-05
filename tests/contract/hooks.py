"""Schemathesis hooks: a fresh Idempotency-Key per request (task T060).

Generated keys repeat across test cases; a repeated key with another body is a correct
`422 idempotency-key-reused`, not a contract failure. Key reuse is covered by the Rust HTTP tests.
`before_call` runs in every phase (examples, coverage, fuzzing, stateful).
"""

import uuid

import schemathesis


@schemathesis.hook
def before_call(ctx, case, **kwargs):
    if case.headers and "Idempotency-Key" in case.headers:
        case.headers["Idempotency-Key"] = str(uuid.uuid4())
