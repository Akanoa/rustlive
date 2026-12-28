#!/usr/bin/env bash
# The tests of demo/tricky with everything interpreted, under valgrind: nothing may be read or written
# after it was freed. A test can be right and do that, until it is not. Takes some minutes. Linux only.
# Only that is looked for: valgrind does not know the stacks that rustlive switches between.
cd "$(dirname "$0")/demo/tricky"; T=$(mktemp -d)
../../target/release/rustlive hybrid . test --lib --no-run > $T/build 2>&1 || { tail -20 $T/build; exit 1; }
export T B=$(ls -t target/rustlive/target/debug/deps/tricky-* | grep -v '\.d$' | head -1)
export LIVE=all LIVE_QUIET=1 LIVE_SKIP=state::Shelf::put,generic::sinks,found::Plan::finish,found::Desk::pop,found::Desk::take
some() { valgrind --max-stackframe=100000000 --error-limit=no --num-callers=30 $B --test-threads=1 --exact "$@" > "$T/log.$$" 2>&1; }
export -f some
LIVE= $B --list 2>/dev/null | sed -n 's/: test$//p' | grep "${1:-.}" > $T/list
# Most of the time goes into starting, so several tests share a program.
xargs -P "$(nproc)" -n 12 bash -c 'some "$@"' _ < $T/list
echo "$(wc -l < $T/list) tests, $(sed -n 's/^test result: .* \([0-9]*\) passed.*/\1/p' $T/log.* | paste -sd+ | bc) of them ok, $(cat $T/log.* | grep -ac "free'd") uses of freed memory"
bad=$(grep -la "free'd" $T/log.*)
for f in $bad; do echo "== one of:"; grep -a "^test .*::" $f; grep -a -m1 -B45 "free'd" $f | grep "Invalid\| by \| at \|Address" | grep -v "corosensei\|stack_call\|LocalKey\|???" | cut -c1-200 | head -40; done
[ -z "$bad" ]
