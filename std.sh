#!/usr/bin/env bash
# All that `demo/matrix` can make: twelve thousand small functions, one for every method of `std` in daily
# use, for values of many kinds, in every way such a value can get into a function, and more than two
# thousand calls of functions with type parameters. Then two thousand more for a type without a `clone`,
# and seven thousand that change something behind a `&mut`, in each way to get one. Five thousand with
# `u128` and `i128`, and a thousand with what each kind of number gives at its edges, or how it stops.
# `check.sh` takes every 10th of the first.
#
#     ./std.sh           compiles them, interprets each one, and compares what comes out
#     ./std.sh FILTER    only those with this in their name
#
# It may refuse some up front, and start over for a few. It may never give something else. The first time
# takes some minutes. The folder is `target/std`.
cd "$(dirname "$0")"; ROOT=$PWD; only=$1; bad=0
export RUSTUP_TOOLCHAIN=${RUSTUP_TOOLCHAIN:-stable}
# Nothing is edited here, and that would be gigabytes.
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}
one() { # NAME AT_LEAST MAKE..: writes the crate, compiles it, compares
  local D=$ROOT/target/std/$1 T=$(mktemp -d) least=$2 B skip code r; shift 2; mkdir -p $D/src
  ( cd demo/matrix; cp Cargo.toml Cargo.lock *.py *.txt $D/; cp src/kinds.rs src/main.rs $D/src/ )
  # Unchanged sources stay as they are, so that nothing is compiled again.
  ( cd $D; md5sum *.py *.txt src/kinds.rs src/main.rs > $T/sum; cmp -s $T/sum sum || { for m in "$@"; do python3 $m || exit 1; done; cp $T/sum sum; } ) || return 1
  target/release/rustlive hybrid $D build > $T/build 2>&1; code=$?; B=$D/target/rustlive/target/debug/matrix
  [ $code = 0 ] && [ -x $B ] || { grep -A6 "^error" $T/build | head -60; tail -5 $T/build; echo "it was not built: exit code $code"; return 1; }
  $B "$only" > $T/right 2> /dev/null
  # These only call the others.
  skip=$(LIVE_LIST=1 $B 2>/dev/null | grep -E "::run$|kinds::" | paste -sd,),all,lib::all,g0::run,$(seq -f c%g::run -s, 0 99)
  LIVE=all LIVE_SKIP=$skip LIVE_LOG=1 LIVE_ERRORS=$T/errors $B "$only" > $T/got 2> $T/log; code=$?; touch $T/errors
  python3 - $T $code $least "$only" <<'P'
import re, sys
at, code, least, only = sys.argv[1:]
read = lambda name: open(f'{at}/{name}', errors='replace').read().split('\n')
lines = lambda name: dict(l.split('\t', 1) for l in read(name) if '\t' in l)
right, got = lines('right'), lines('got')
refused = {m[1] for m in (re.match(r'  (\S+): ', l) for l in read('log')) if m}
again = {m[1] for m in (re.match(r'again: (\S+): ', l) for l in read('errors')) if m}
name = lambda n: n.split(' [')[0]
bad = [n for n in right if got.get(n) != right[n]]
no = [n for n in right if n not in bad and name(n) in refused]
twice = [n for n in right if n not in bad and name(n) in again and n not in no]
print(f'{len(right)} functions of std: {len(right) - len(bad) - len(no) - len(twice)} right, {len(no)} refused, {len(twice)} started over, {len(bad)} wrong')
for l in sorted({l[7:] for l in read('errors') if l.startswith('again: ')})[:40]: print(f'  started over: {l[:250]}')
for n in bad[:40]: print(f'\n{n}\n  is     {got.get(n, "missing")[:300]}\n  not    {right[n][:300]}')
if code != '0': print(f'\nit stopped: exit code {code}'); print('\n'.join(read('log')[-20:]))
enough = only or len(right) > int(least) and len(no) * 15 < len(right) and len(twice) * 200 < len(right)
if not enough: print('too few of them')
sys.exit(bool(bad) or code != '0' or not enough)
P
  r=$?; rm -rf $T; return $r
}
one all 14000 "open.py" "make.py" || bad=1
one id 2000 "make.py id" || bad=1
one ways 7000 "ways.py" || bad=1
one wide 5000 "make.py wide" || bad=1
one edges 1000 "edges.py" || bad=1
exit $bad
