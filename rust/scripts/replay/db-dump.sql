-- One line per table: its row count, then a hash of its rows. See db-dump.sh.
CREATE FUNCTION pg_temp.stable(j jsonb, cutoff timestamptz) RETURNS jsonb
LANGUAGE sql IMMUTABLE AS $$
  SELECT coalesce(jsonb_object_agg(key,
           CASE WHEN jsonb_typeof(value) = 'string'
                 AND value #>> '{}' ~ '^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d'
                 AND (value #>> '{}')::timestamptz > cutoff
                THEN '"<after-snapshot>"'::jsonb ELSE value END), '{}'::jsonb)
    FROM jsonb_each(j)
$$;
SELECT format(
  $q$SELECT %L || ' rows=' || count(*) || E'\n' || %L || ' md5 ' ||
            md5(coalesce(string_agg(r, E'\n' ORDER BY r), ''))
       FROM (SELECT pg_temp.stable(to_jsonb(t), %L::timestamptz)::text AS r FROM %I.%I t) s$q$,
  schemaname || '.' || tablename, schemaname || '.' || tablename, :'cutoff', schemaname, tablename)
  FROM pg_tables
 -- `shared_state`: the request limiter's counters (migration 0183), so a
 -- request counted twice, or not at all, shows as a different row.
 WHERE schemaname IN ('public', 'stats', 'shared_state')
   -- Rewritten by the worker at boot and on the hour, not by any request.
   AND tablename <> 'group_ranks'
   -- Filled by the worker at twenty past every hour from the news feeds of
   -- the day (`theta.news-ingest`), where the runner can reach them: a writes
   -- replay that crosses that minute would differ by the news, not by the port.
   AND tablename <> 'news_items'
 ORDER BY schemaname, tablename
\gexec
