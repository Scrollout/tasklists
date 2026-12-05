-- Prefix for crates/repository/tests/query_plans.rs: the generic plan of a parameterized
-- query as JSON, without bound values (PostgreSQL 16+). The test appends each query file.
-- A bare prefix is no complete statement, so the parser check is off for its line.
EXPLAIN (GENERIC_PLAN, FORMAT JSON) -- noqa: PRS
