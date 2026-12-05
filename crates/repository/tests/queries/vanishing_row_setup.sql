-- Makes the stored key row vanish between the conflicting claim and the read of the stored
-- row, as the sweeper does when it deletes an expired row in between: a row-level security
-- policy on SELECT runs a function once that deletes the row and hides it. The function skips
-- the policy check of the claim's own INSERT.
CREATE ROLE vanish_app LOGIN PASSWORD 'vanish';
GRANT ALL ON ALL TABLES IN SCHEMA public TO vanish_app;
CREATE TABLE vanish_gate (used boolean NOT NULL);
INSERT INTO vanish_gate VALUES (false);
CREATE FUNCTION vanish_once() RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER AS $$
BEGIN
    IF current_query() NOT ILIKE '%select%' OR (SELECT used FROM vanish_gate) THEN
        RETURN true;
    END IF;
    UPDATE vanish_gate SET used = true;
    DELETE FROM idempotency_keys;
    RETURN false;
END $$;
GRANT EXECUTE ON FUNCTION vanish_once() TO vanish_app;
ALTER TABLE idempotency_keys ENABLE ROW LEVEL SECURITY;
CREATE POLICY vanish_select ON idempotency_keys FOR SELECT USING (vanish_once());
CREATE POLICY vanish_insert ON idempotency_keys FOR INSERT WITH CHECK (true);
CREATE POLICY vanish_update ON idempotency_keys FOR UPDATE USING (true) WITH CHECK (true);
