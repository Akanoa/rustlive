#!/usr/bin/env bash
# Everything that can be checked without a project of somebody else.
cd "$(dirname "$0")/demo"; R=../target/release/rustlive; T=$(mktemp -d); bad=0
# result NAME FILE: what a program with tests said, which has to be that all is well
result() { local r; r=$(grep "^test result:" "$2" | grep -v -m1 " ok\. " || grep -m1 "^test result:" "$2"); echo "$1: ${r:-no result}"; case "$r" in *" ok. "*) ;; *) bad=1; tail -40 "$2";; esac; }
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
export LIVE_SKIP=state::Shelf::put,generic::sinks,found::Plan::finish,found::Desk::pop,found::Desk::take; all $R hybrid tricky test > $T/tricky.i 2>&1; unset LIVE_SKIP; result "tricky, interpreted" $T/tricky.i
# The same with any part of it interpreted. (Windows has no room for that many names in a variable.)
mixes() { $R hybrid tricky test --no-run --lib > /dev/null 2> $T/mixes.b; local B=$(sed -n 's/.*Executable unittests .*(\(.*\))$/\1/p' $T/mixes.b | tail -1); [ -x "$B" ] || B=$PWD/tricky/$B; (cd tricky; LIVE_SKIP=state::Shelf::put,generic::sinks,found::Plan::finish,found::Desk::pop,found::Desk::take python3 ../../projects/mix.py $B 15); }
[ "$OS" = Windows_NT ] || { m=$(mixes) && echo "tricky, mixed: $m" || { wrong "tricky, mixed"; echo "$m"; }; }
# After an edit, tests that are built already start right away. What rustc said about a function holds for
# all of it that is as it was. A type error is found, although the interpreter does not look for any.
edited() { # WHAT FOR TO HAS_TO_SAY
  sed "s|$2|$3|" $T/tables.rs > tricky/src/tables.rs; $R hybrid tricky test --lib tables::tests::${TEST:-t_before} > $T/edited 2>&1
  cmp -s $T/tables.rs tricky/src/tables.rs || ! grep -q "$4" $T/edited || ! grep -q "$5" $T/edited && { wrong "an edit, tested: $1"; tail -30 $T/edited; } || echo "an edit, tested: $1: ok"
}
cp tricky/src/tables.rs $T/tables.rs; N="nothing was built, interpreted: tables::before"
edited "a line more" "    let one = 1;" "    let one = 1; let _more = 2;" "1 passed" "$N"
edited "a mistake" "l.len() { break; } at += 1;" "l.len() { break; } at += 2;" "1 failed" "$N"
edited "a type error" "    let one = 1;" "    let one = 1; let _more: u32 = \"2\";" "mismatched types" "1 passed"
# A number where a text was, which had been taken out: nobody may drop that text once more.
TEST=t_rename edited "a value of another type" "s.name = had + \"!\";" "s.name = had.len();" "mismatched types" "writing a changed"
cp $T/tables.rs tricky/src/tables.rs
# A macro of the project is code of every function that uses it. One that is still a macro somewhere needs a build.
cp tricky/src/spelled.rs $T/spelled.rs
$R hybrid tricky test --no-run > /dev/null 2>&1
spelled() { # WHAT FOR TO HAS_TO_SAY
  sed "s/$2/$3/" $T/spelled.rs > tricky/src/spelled.rs; $R hybrid tricky test --lib spelled:: > $T/edited 2>&1
  cmp -s $T/spelled.rs tricky/src/spelled.rs || ! grep -q "$4" $T/edited || ! grep -q "$5" $T/edited && { wrong "a macro, edited: $1"; tail -30 $T/edited; } || echo "a macro, edited: $1: ok"
}
spelled "what it is given" "ok!(e.parse" "ok!(e.trim().parse" "test result: ok" "nothing was built, interpreted: spelled::sum"
spelled "itself" "'e' | 'i'" "'q' | 'i'" "1 failed" "t_vowels ... FAILED"
spelled "one that knows its function" "left -= .n;" "left -= \$n + 1;" "1 failed" "the macro take changed"
cp $T/spelled.rs tricky/src/spelled.rs
# A module is taken out for a moment. What rustc did not take then is fine once it is back.
mkdir -p $T/away/src; printf '[package]\nname = "away"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n' > $T/away/Cargo.toml
printf 'use std::collections::BTreeMap;\n#[derive(Debug, Default)] pub struct Word { pub n: u32 }\npub fn count(t: &str) -> BTreeMap<String, Word> { let mut m: BTreeMap<String, Word> = BTreeMap::new(); for w in t.split(\x27 \x27) { m.entry(w.to_string()).or_default().n += 1; } m }\n' > $T/away/src/words.rs
for m in "mod words; fn main() { println!(\"{:?}\", words::count(\"a b a\")); }" "fn main() {}" "mod words; fn main() { println!(\"{:?}\", words::count(\"a b a\")); }"; do echo "$m" > $T/away/src/main.rs; $R hybrid $T/away build > $T/away.b 2>&1; done
B=$T/away/target/rustlive/target/debug/away; [ "$(LIVE_ERRORS=$T/away.e LIVE=only:words::count LIVE_QUIET=1 $B)" = '{"a": Word { n: 2 }, "b": Word { n: 1 }}' ] && ! grep -q "^again" $T/away.e 2>/dev/null && ! grep -q "words::" $T/away/target/rustlive/crates/away/rejected.txt && echo "a module, out and in: ok" || { wrong "a module, out and in"; tail -5 $T/away.b; cat $T/away.e $T/away/target/rustlive/crates/away/rejected.txt; }
# Code that is the first to use something: it gives the right result, or it waits for the compiler (which has no time here).
mkdir -p $T/fresh/src $T/none; touch $T/none/busy; printf '[package]\nname = "fresh"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n' > $T/fresh/Cargo.toml
fresh() { # FILE AT_LEAST [LIVE_SURE=1: what it is not sure of waits as well]
  rustc --edition 2021 -A warnings $1.rs -o $T/fresh.bin && $T/fresh.bin > $T/fresh.n; sed '/^pub fn .*}$/s/ {.*/ { unimplemented!() }/' $1.rs > $T/fresh/src/main.rs; $R hybrid $T/fresh build > $T/fresh.b 2>&1; cp $1.rs $T/fresh/src/main.rs; rm -f $T/fresh.e
  env $3 LIVE_PATCH=$T/none LIVE_ERRORS=$T/fresh.e LIVE_QUIET=1 $T/fresh/target/rustlive/target/debug/fresh > $T/fresh.r 2> $T/fresh.t; grep -v 'Err("not implemented")' $T/fresh.r > $T/fresh.i; n=$(grep -c . $T/fresh.i); grep -vxFf $T/fresh.n $T/fresh.i > $T/fresh.d
  [ $n -ge $2 ] && [ ! -s $T/fresh.d ] && echo "never compiled before, $1: $n of $(grep -c . $T/fresh.n) at once: ok" || { wrong "never compiled before, $1: $n"; cat $T/fresh.d $T/fresh.e; tail -5 $T/fresh.b $T/fresh.t; }
}
fresh fresh 20; fresh known 28 LIVE_SURE=1; fresh ours 17 LIVE_SURE=1
# Each function interpreted alone, with everything around it compiled: it gives the right result or
# says before it starts that it cannot (exit code 9). It never stops halfway.
alone() { # DIR AT_LEAST [ONE_IN: so many may be refused, or 5]
  local B k c n=0 no=0 stops=0
  $R hybrid $1 test --no-run --lib > /dev/null 2> $T/alone.b; B=$(sed -n 's/.*Executable unittests .*(\(.*\))$/\1/p' $T/alone.b | tail -1)
  [ -x "$B" ] || B=$1/$B
  for k in $(grep -oh 'r\.entries\.insert("[^"]*")' $1/target/rustlive/app/src/__live/mod.rs | sed 's/.*("//; s/")//' | sort -u); do
    n=$((n+1)); LIVE_QUIET=1 LIVE=only:$k $B > $T/alone 2>&1; c=$?
    [ $c = 0 ] || { [ $c = 9 ] && no=$((no+1)) || { stops=$((stops+1)); echo "$k alone:"; grep -m1 -A1 "not supported\|panicked" $T/alone; }; }
  done
  [ $n -ge $2 ] && [ $stops = 0 ] && [ $((no*${3:-5})) -lt $n ] && echo "$1, each function alone: ok" || wrong "$1, each function alone ($n, $no refused, $stops wrong)"
}
alone tricky 480
# The same with types and macros of other crates.
rm -f others/target/rustlive/crates/*/rejected.txt; # Every third of these is there because it is hard, see `others/src/known.rs`.
alone others 60 3
# A library without `std`.
rm -f bare/target/rustlive/crates/*/rejected.txt; alone bare 20
all $R hybrid others test > $T/others.i 2>&1; result "others, interpreted" $T/others.i
# `Mut<Health>` counts who comes to change it. What is as it was does that where rustc said; what is new is for rustc.
cp others/src/watch.rs $T/watch.rs
noticed() { # WHAT TO HAS_TO_SAY
  sed "s|w.now -= by; w.had.push(by);|$2|" $T/watch.rs > others/src/watch.rs; $R hybrid others test --lib watch::tests::of_ours > $T/edited 2>&1
  cmp -s $T/watch.rs others/src/watch.rs || ! grep -q "$3" $T/edited || ! grep -q "1 passed" $T/edited && { wrong "behind a DerefMut: $1"; tail -30 $T/edited; } || echo "behind a DerefMut: $1: ok"
}
noticed "what was there" "w.had.push(by); let more = 0; w.now -= by + more;" "nothing was built, interpreted: watch::hurt"
noticed "a new variable" "let x = \&mut *w; x.now -= by; x.had.push(by);" "only rustc can tell where that is called"
cp $T/watch.rs others/src/watch.rs
# What a function costs does not depend on how much there is that it only passes on.
rm -f size/target/rustlive/crates/*/rejected.txt; $R hybrid size build > $T/size.b 2>&1; B=size/target/rustlive/target/debug/size; [ -x $B ] || { wrong size; tail -20 $T/size.b; }
for try in 1 2 3; do LIVE_QUIET=1 LIVE_SKIP=outside::len,outside::sum,outside::owns LIVE_ERRORS=$T/size.e LIVE=all $B 1000 300000 > $T/size; awk '$NF > 5' $T/size > $T/size.d; [ $(grep -c . $T/size) -gt 25 ] && [ ! -s $T/size.d ] && [ ! -s $T/size.e ] && break; done
[ $(grep -c . $T/size) -gt 25 ] && [ ! -s $T/size.d ] && [ ! -s $T/size.e ] && echo "300 times more of everything: as fast" || { wrong "300 times more of everything"; cat $T/size $T/size.e; }
# What it prints, alone: tests that run at the same time write into the middle of each other's lines.
for m in "" all; do LIVE=$m $R hybrid tricky test printing -- --nocapture --test-threads=1 > $T/tricky.p 2>&1; grep -q "hello a b$" $T/tricky.p && grep -q "^done" $T/tricky.p || { wrong "what tricky prints"; tail -20 $T/tricky.p; }; done
# The methods of `std` in daily use, for values of many kinds: a thousand small functions, which
# have to give the same interpreted. `matrix/make.py` writes them, and ten times as many if asked.
# Those of `matrix/open.py` have type parameters.
rm -f matrix/target/rustlive/crates/*/rejected.txt; $R hybrid matrix build > $T/mx.b 2>&1; B=matrix/target/rustlive/target/debug/matrix; [ -x $B ] || tail -20 $T/mx.b
$B > $T/mx.n; S=$(LIVE_LIST=1 $B 2>/dev/null | grep "kinds::" | paste -sd,),all,lib::all,$(seq -f c%g::run -s, 0 20),g0::run; LIVE_SKIP=$S LIVE_ERRORS=$T/mx.e LIVE=all $B > $T/mx.r 2> $T/mx.t; touch $T/mx.e
n=$(grep -c . $T/mx.n); again=$(grep -c "^again: " $T/mx.e); diff $T/mx.n $T/mx.r > $T/mx.d && [ $n -gt 1000 ] && [ $((again*50)) -lt $n ] && echo "$n functions of std: same" || { wrong "$n functions of std ($again started over)"; head -20 $T/mx.d; }
# Without a change, nothing is compiled again.
$R hybrid tricky build > /dev/null 2>&1; touch $T/then; sleep 1; $R hybrid tricky build > /dev/null 2>&1
[ -n "$(find tricky/target/rustlive/target/debug -type f -name 'tricky-*')" ] && [ -z "$(find tricky/target/rustlive/target/debug -type f -name 'tricky-*' -newer $T/then)" ] && echo "built once: ok" || wrong "nothing changed, but it was built again"
# What the interpreter only finds out on the way that it cannot do. Nobody noticed that it tried, so
# these run again from the start, compiled: never a wrong result, and never half of one.
LIVE_ERRORS=$T/over.e all $R hybrid tricky test -- --ignored > $T/over.r 2>&1; result "started over" $T/over.r
[ "$(grep -c "^again: " $T/over.e)" -ge 2 ] || { wrong "started over, but it says nothing"; cat $T/over.e; }
# A workspace: three crates that use the same names for different things.
$R hybrid many test > $T/many.r 2>&1; result many $T/many.r
export LIVE_SKIP=app::same,app::code; all $R hybrid many test > $T/many.i 2>&1; result "many, interpreted" $T/many.i; unset LIVE_SKIP
# Edits programs while they run.
for d in live many solo; do $d/run.sh > $T/$d.l 2>&1 && echo "$d, edited: ok" || { wrong "$d, edited"; tail -60 $T/$d.l; tail -40 $d/target/err.txt; }; done
rm -rf $T
[ $bad = 0 ] && echo "all is well" || echo "something is wrong"
exit $bad
