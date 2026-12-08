-- One line per table: its row count, then a hash of its rows. See db-dump.sh.
--
-- ONE statement, read-only (#139). It runs after every recorded case, so its
-- cost is most of a replay's. It used to create a `pg_temp` function and run
-- a query per table; the function was a catalog write and a commit on every
-- call, and the per-table queries were each a round trip. Now the first
-- query below writes one UNION ALL over every table, which `\gexec` runs:
-- the same lines in the same order, byte for byte.
--
-- A row is hashed as its JSON with every timestamp later than the snapshot
-- (:cutoff) written "<after-snapshot>" (the `CASE` below).
SELECT 'SELECT string_agg(line, E''\n'' ORDER BY n) FROM (' || string_agg(format(
  $q$SELECT %s AS n, %L || ' rows=' || count(*) || E'\n' || %L || ' md5 ' ||
            md5(coalesce(string_agg(r, E'\n' ORDER BY r), '')) AS line
       FROM (SELECT (SELECT coalesce(jsonb_object_agg(key,
                 CASE WHEN jsonb_typeof(value) = 'string'
                       AND value #>> '{}' ~ '^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d'
                       AND (value #>> '{}')::timestamptz > %L::timestamptz
                      THEN '"<after-snapshot>"'::jsonb ELSE value END), '{}'::jsonb)
                FROM jsonb_each(to_jsonb(t)))::text AS r FROM %I.%I t) s$q$,
  n, schemaname || '.' || tablename, schemaname || '.' || tablename, :'cutoff', schemaname, tablename),
  ' UNION ALL ' ORDER BY n) || ') lines'
  FROM (SELECT schemaname, tablename, row_number() OVER (ORDER BY schemaname, tablename) AS n
          FROM pg_tables
         -- `shared_state`: the request limiter's counters (migration 0183), so a
         -- request counted twice, or not at all, shows as a different row.
         WHERE schemaname IN ('public', 'stats', 'shared_state')
           -- Rewritten by the worker at boot and on the hour, not by any request.
           AND tablename <> 'group_ranks'
           -- Filled by the worker at twenty past every hour from the news feeds of
           -- the day (`theta.news-ingest`), where the runner can reach them: a writes
           -- replay that crosses that minute would differ by the news, not by the port.
           AND tablename <> 'news_items') tables
\gexec
