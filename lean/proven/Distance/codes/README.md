# Published codes

`girard-n062-k033-d07.txt` is the [[62,33,7]] code `round2-003` from Marin André Girard, [qubit-stabilizer-codes-2026](https://github.com/MarinAndreGirard/qubit-stabilizer-codes-2026), file `codes/stabilizers/n062_k033_d07.txt`. It is licensed CC BY 4.0 and kept here unchanged, sha256 `0f0506bc36b84be4ef0b9b0911271b718857e51521da5ab7914cb6b39d59ee19`, as that repository's `codes.csv` lists it.

```sh
cd lean/proven
sha256sum Distance/codes/girard-n062-k033-d07.txt
python3 Distance/symplectic.py Distance/codes/girard-n062-k033-d07.txt | python3 Distance/certify.py 3 | Distance/out/checker
```
