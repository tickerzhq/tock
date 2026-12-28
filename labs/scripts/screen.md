# Offline selection in the Labs batch runner

Use Node 24.22.3 from labs/. Create a private local directory outside public/. Existing neural and memory invocations keep their existing output paths. The screen mode has no Worker imports, production counters, network requests, dependencies or schedule.

```sh
out=$(mktemp -d)
node scripts/batch.mjs screen "$out" 20000 512 64
node scripts/batch.mjs screen "$out" 20000 512 64 --compare
node --test tests/screen.test.mjs
```

Arguments are existing local directory, first seed, pool size (1 to 4096) and query budget (1 to pool size). The default runs only fixed selection. Each pair has network parents 2s and 2s+1. For every row in sender A, sender B and receiver B, compute twice the maximum absolute weight minus the sum of absolute weights. Prioritize pairs with any nonpositive margin, breaking ties by ascending seed. No TEST patterns or answers enter the ranking. Selection requires local training or access to weights. The incumbent neural function still scores each queried seed.

Comparison mode adds ascending order, shuffled order with salt zero and the prior sequential policy with a uniform Beta prior and mean plus one standard deviation. The sequential policy sees only its own earlier labels. Results for repeated queries are cached across arms. Each arm has the same label budget. CPU costs differ. The primary count is pairs with at least one chosen4 error. Excess counts pairs with such an error on a pattern both native partners decode correctly.

## Local archive contract

The filename is SHA-256 of JSON.stringify(data) followed by .json. Identical completed runs are idempotent. A temporary file is flushed and linked exclusively on the same filesystem. Existing conflicting bytes cause an error. The v1 envelope stores source hashes, settings, every candidate, network parent seeds, all selected IDs and sequential decisions, complete original neural scores plus chosen4, both native partners and latent16 witnesses for every queried TEST pattern. Skipped candidates are the pool minus the selected IDs. Keep the pinned source revision alongside these records. This preserves completed experimental outputs including wrong predictions. Interrupted processes, unqueried outcomes and infrastructure errors are outside this fixture. Execution attempts would require separate occurrence IDs and a durable start/completion journal before any production use. No retention policy for the actual Worker is changed.

Verify a file using the matching source revision, from labs/.

```sh
node --input-type=module -e 'import {verify} from "./scripts/screen.mjs"; import {readFileSync} from "node:fs"; verify(JSON.parse(readFileSync(process.argv[1])))' "$out"/REPLACE_WITH_ID.json
```

The verifier regenerates the bounded run and checks exact schema, hashes, decisions and results. A content hash detects modification against a known ID. It does not authenticate who ran the experiment.
