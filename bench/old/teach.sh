#!/usr/bin/env bash
# Grade the raw answers of bench/teach again and run its tests. No model is asked.
# The study is frozen: it reads ten rules by their path in this repository, in the words of its day. This lays
# out a copy in target/ with those rules and the compiler from the commit bench/teach/compiler.sh names, so
# neither the study nor today's rules change. LEAN names the Lean binary.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
bin="$("$root/bench/teach/compiler.sh")"
then="$root/target/teach-compiler/src"
out="$root/target/teach-study"
rm -rf "$out"
mkdir -p "$out/bench/test" "$out/site/public" "$out/examples"
cp -r "$root/bench/teach" "$out/bench/teach"
cp "$root/bench/test/teach-loop.test.mjs" "$out/bench/test/"
cp -r "$then/rules" "$out/rules"
cp -r "$then/examples/vintage" "$out/examples/vintage"
cp -r "$then/site/public/recount" "$out/site/public/recount"
ln -s "$root/site/node_modules" "$out/site/node_modules"
cd "$out"
export TYPESHI_BIN="$bin"
node bench/teach/loop.mjs regrade
node --test bench/test/teach-loop.test.mjs
