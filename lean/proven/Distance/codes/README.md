# Published codes

`girard-n062-k033-d07.txt` is the [[62,33,7]] code `round2-003` from Marin André Girard, [qubit-stabilizer-codes-2026](https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026), file `codes/stabilizers/n062_k033_d07.txt`. It is licensed CC BY 4.0 and kept here unchanged, sha256 `0f0506bc36b84be4ef0b9b0911271b718857e51521da5ab7914cb6b39d59ee19`, as that repository's `codes.csv` lists it.

`girard-n053-k030-d06.txt` is that repository's [[53,30,6]] code `round2-001` (`codes/stabilizers/n053_k030_d06.txt`, commit `1dfc1a4`), also CC BY 4.0 and unchanged, sha256 `b4071c0329e01c8f910909a58e3d0cff35cb9fc5ee7c402d96f56e3ebba9762c`, as its `codes.csv` lists it.

These four runs used the earlier checker for up to 63 qubits, which read one byte per system call:

| Code | t | Paulis | Certificate | Checker | Verdict |
| --- | --- | --- | --- | --- | --- |
| [[62,33,7]] | 3 | 1,038,346 | 96.6 MB | 53 s | 1: distance at least 7 |
| [[62,33,7]] | 4 | 46,223,791 | 4.3 GB | 39 min 42 s | 0 |
| [[53,30,6]] | 2 | 12,562 | 1.0 MB | 0.2 s | 1: distance at least 5 |
| [[53,30,6]] | 3 | 645,064 | 50.3 MB | 11.7 s | 0, as it must be at distance 6 |

All 22 of Girard's codes with d = 5 or 7 are also recounted by `recount.py` with the checker for up to 256 qubits; their verdicts are in `records.json`.

```sh
cd lean/proven
sha256sum Distance/codes/girard-n062-k033-d07.txt
python3 Distance/symplectic.py Distance/codes/girard-n062-k033-d07.txt | python3 Distance/certify.py 3 | Distance/out/checker
```
