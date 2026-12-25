#!/bin/bash
# Compare rustlive with real rustc output, byte for byte.
cd "$(dirname "$0")/demo"; R=../target/release/rustlive
for f in misc cpu; do rustc --edition 2021 -A warnings -O $f.rs -o /tmp/$f.bin && /tmp/$f.bin > /tmp/$f.n 2>/tmp/$f.nt; $R run $f.rs > /tmp/$f.r 2>/tmp/$f.rt; diff /tmp/$f.n /tmp/$f.r > /tmp/$f.d && echo "$f: same" || { echo "$f: DIFFERENT"; head -20 /tmp/$f.d; grep -v "^[a-z]* [0-9.]*$" /tmp/$f.rt; }; done
(cd calc && cargo run -q 2>/dev/null) > /tmp/calc.n; $R run calc/src/main.rs > /tmp/calc.r; diff /tmp/calc.n /tmp/calc.r && echo "calc: same"
$R test calc/src/main.rs
# Everything that went wrong once: compiled by rustlive, then interpreted.
rm -f tricky/target/rustlive/crates/*/rejected.txt many/target/rustlive/crates/*/rejected.txt
for m in "" all; do LIVE=$m; [ -z "$m" ] && unset LIVE || export LIVE; timeout 600 $R hybrid tricky test -- --nocapture > /tmp/tricky.r 2>&1; a=$(grep -c "^test .* ok$\|^ok$" /tmp/tricky.r); echo "tricky${m:+, interpreted}: $(grep -m1 "^test result" /tmp/tricky.r || tail -5 /tmp/tricky.r)"; grep -q "^hello a b$" /tmp/tricky.r || echo "tricky: what it prints got lost"; done
# These have to be refused, with a message: never a wrong result without one.
LIVE=all timeout 600 $R hybrid tricky test -- --ignored > /tmp/refused.r 2>&1; [ "$(grep -c "^rustlive: .* not supported" /tmp/refused.r)" = 3 ] && ! grep -q "left:" /tmp/refused.r && echo "refused: ok" || { echo "refused: DIFFERENT"; grep "^test\|not supported\|left:\|right:" /tmp/refused.r; }
# A workspace: three crates that use the same names for different things.
for m in "" all; do LIVE=$m; [ -z "$m" ] && unset LIVE || export LIVE; LIVE_SKIP=app::same,app::code timeout 600 $R hybrid many test > /tmp/many.r 2>&1; echo "many${m:+, interpreted}: $(grep -m1 "^test result" /tmp/many.r || tail -5 /tmp/many.r)"; done; unset LIVE
# Edits programs while they run.
for d in live many; do $d/run.sh > /tmp/$d.r 2>&1 && echo "$d, edited: ok" || { echo "$d, edited: DIFFERENT"; cat /tmp/$d.r; }; done
