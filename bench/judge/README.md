# The judge

<!-- site: section=docs group=Reference -->

[judge.tock](judge.tock) scores two forecasters. Tickerz uses it on Virgil, the engine that forecasts its daily counts: the program that tests
Virgil against other models works out the errors in Python, and this one works them out again from the forecasts. If the two differ in the
fourth decimal, the result is not published (`engine/factory/judge.py` in tickerz).

The errors are of whole counts, so whole numbers are enough and tock has nothing else. It shares no code with the Python. It checks the
arithmetic of a score. It cannot tell whether a forecast was made without seeing the answer.

```
node bench/judge/judge.mjs rows.json     # needs rustc
node --test bench/test/judge.test.mjs    # a case worked out by hand, the cap, and the compiled program against the interpreter
```

A row is the answer, the series' usual change in thousandths, and three counts from each forecaster. A file is `{"series": [[row, ...], ...]}`.
