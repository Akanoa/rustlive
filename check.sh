#!/bin/bash
# Compare rustlive with real rustc output, byte for byte.
cd "$(dirname "$0")/demo"; R=../target/release/rustlive
for f in misc cpu; do rustc --edition 2021 -A warnings -O $f.rs -o /tmp/$f.bin && /tmp/$f.bin > /tmp/$f.n 2>/tmp/$f.nt; $R run $f.rs > /tmp/$f.r 2>/tmp/$f.rt; diff /tmp/$f.n /tmp/$f.r > /tmp/$f.d && echo "$f: same" || { echo "$f: DIFFERENT"; head -20 /tmp/$f.d; grep -v "^[a-z]* [0-9.]*$" /tmp/$f.rt; }; done
(cd calc && cargo run -q 2>/dev/null) > /tmp/calc.n; $R run calc/src/main.rs > /tmp/calc.r; diff /tmp/calc.n /tmp/calc.r && echo "calc: same"
$R test calc/src/main.rs
# Everything that went wrong once: compiled by rustlive, then interpreted.
rm -f tricky/target/rustlive/rejected.txt
for m in "" all; do LIVE=$m; [ -z "$m" ] && unset LIVE || export LIVE; timeout 600 $R hybrid tricky test -- --nocapture > /tmp/tricky.r 2>&1; a=$(grep -c "^test .* ok$\|^ok$" /tmp/tricky.r); echo "tricky${m:+, interpreted}: $(grep -m1 "^test result" /tmp/tricky.r || tail -5 /tmp/tricky.r)"; grep -q "^hello a b$" /tmp/tricky.r || echo "tricky: what it prints got lost"; done
# Edits a program while it runs.
live/run.sh > /tmp/live.r 2>&1 && echo "live: ok" || { echo "live: DIFFERENT"; cat /tmp/live.r; }
