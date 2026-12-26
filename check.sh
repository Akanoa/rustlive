#!/usr/bin/env bash
# Everything that can be checked without a project of somebody else.
cd "$(dirname "$0")/demo"; R=../target/release/rustlive; T=$(mktemp -d); bad=0
# result NAME FILE: what a program with tests said, which has to be that all is well
result() { local r; r=$(grep -m1 "^test result:" "$2"); echo "$1: ${r:-no result}"; case "$r" in *" ok. "*) ;; *) bad=1; tail -40 "$2";; esac; }
wrong() { echo "$1: DIFFERENT"; bad=1; }
# The interpreter alone, compared with real rustc, byte for byte.
for f in misc cpu; do
  rustc --edition 2021 -A warnings -O $f.rs -o $T/$f.bin && $T/$f.bin > $T/$f.n 2> $T/$f.nt; $R run $f.rs > $T/$f.r 2> $T/$f.rt
  diff $T/$f.n $T/$f.r > $T/$f.d && echo "$f: same" || { wrong $f; head -20 $T/$f.d; grep -v "^[a-z]* [0-9.]*$" $T/$f.rt; }
done
(cd calc && cargo run -q 2>/dev/null) > $T/calc.n; $R run calc/src/main.rs > $T/calc.r; diff $T/calc.n $T/calc.r && echo "calc: same" || wrong calc
$R test calc/src/main.rs > $T/calc.t 2>&1; result "calc, its tests" $T/calc.t
# Everything that went wrong once: compiled by rustlive, then interpreted.
rm -f tricky/target/rustlive/crates/*/rejected.txt many/target/rustlive/crates/*/rejected.txt
all() { LIVE=all "$@"; }
$R hybrid tricky test > $T/tricky.r 2>&1; result tricky $T/tricky.r
export LIVE_SKIP=state::Shelf::put,generic::sinks; all $R hybrid tricky test > $T/tricky.i 2>&1; unset LIVE_SKIP; result "tricky, interpreted" $T/tricky.i
# What it prints, alone: tests that run at the same time write into the middle of each other's lines.
for m in "" all; do LIVE=$m $R hybrid tricky test printing -- --nocapture --test-threads=1 > $T/tricky.p 2>&1; grep -q "hello a b$" $T/tricky.p && grep -q "^done" $T/tricky.p || { wrong "what tricky prints"; tail -20 $T/tricky.p; }; done
# Without a change, nothing is compiled again.
$R hybrid tricky build > /dev/null 2>&1; touch $T/then; sleep 1; $R hybrid tricky build > /dev/null 2>&1
[ -z "$(find tricky/target/rustlive/target/debug/deps -name '*tricky*' -newer $T/then)" ] && echo "built once: ok" || wrong "nothing changed, but it was built again"
# These have to be refused, with a message: never a wrong result without one.
all $R hybrid tricky test -- --ignored > $T/refused.r 2>&1
[ "$(grep -c "^rustlive: .* not supported" $T/refused.r)" = 3 ] && ! grep -q "left:" $T/refused.r && echo "refused: ok" || { wrong refused; tail -40 $T/refused.r; }
# A workspace: three crates that use the same names for different things.
$R hybrid many test > $T/many.r 2>&1; result many $T/many.r
export LIVE_SKIP=app::same,app::code; all $R hybrid many test > $T/many.i 2>&1; result "many, interpreted" $T/many.i; unset LIVE_SKIP
# Edits programs while they run.
for d in live many solo; do $d/run.sh > $T/$d.l 2>&1 && echo "$d, edited: ok" || { wrong "$d, edited"; tail -60 $T/$d.l; tail -40 $d/target/err.txt; }; done
rm -rf $T
[ $bad = 0 ] && echo "all is well" || echo "something is wrong"
exit $bad
