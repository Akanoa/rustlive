#!/usr/bin/env bash
# The tests of demo/tricky with everything interpreted, under valgrind: nothing may be read or written
# after it was freed. A test can be right and do that, until it is not. Takes some minutes. Linux only.
# Only that is looked for: valgrind does not know the stacks that rustlive switches between.
cd "$(dirname "$0")/demo/tricky"; T=$(mktemp -d)
../../target/release/rustlive hybrid . test --lib --no-run > $T/build 2>&1 || { tail -20 $T/build; exit 1; }
export T B=$(sed -n 's/.*Executable .*(\(.*\))$/\1/p' $T/build | tail -1)
[ -x "$B" ] || { cat $T/build; echo "no program with the tests"; exit 1; }
export LIVE=all LIVE_QUIET=1 LIVE_SKIP=state::Shelf::put,generic::sinks,found::Plan::finish,found::Desk::pop,found::Desk::take
some() {
    # Valgrind 3.26 crashes now and then with several threads, while it writes down from where something was allocated. Then
    # the same once more without that: what was freed is still noticed, only not who had it.
    for keep in alloc-and-free none; do
        valgrind --keep-stacktraces=$keep --error-limit=no --num-callers=30 $B --test-threads=1 --exact "$@" > "$T/log.$$" 2>&1
        grep -aq "INTERNAL ERROR" "$T/log.$$" || break; echo "valgrind crashed ($keep): $*" | cut -c1-200; grep -a -A30 "INTERNAL ERROR" "$T/log.$$" | cut -c1-200
    done
}
export -f some
# `PART=1/2` takes every second one, for two machines.
at=${PART:-1/1}
LIVE= $B --list 2>/dev/null | sed -n 's/: test$//p' | grep "${1:-.}" | sed -n "${at%/*}~${at#*/}p" > $T/list
[ -s $T/list ] || { echo "no tests in $B"; exit 1; }
# Most of the time goes into starting, so several tests share a program.
xargs -P "$(nproc)" -n 12 bash -c 'some "$@"' _ < $T/list
all=$(wc -l < $T/list); ok=$(sed -n 's/^test result: .* \([0-9]*\) passed; .* \([0-9]*\) ignored.*/\1\n\2/p' $T/log.* | paste -sd+ | bc)
echo "$all tests, $ok of them ok or ignored, $(cat $T/log.* | grep -ac "free'd") uses of freed memory"
bad=$(grep -la "free'd" $T/log.*)
for f in $bad; do echo "== one of:"; grep -a "^test .*::" $f; grep -a -m1 -B45 "free'd" $f | grep "Invalid\| by \| at \|Address" | grep -v "corosensei\|stack_call\|LocalKey\|???" | cut -c1-200 | head -40; done
[ "$all" = "$ok" ] || { echo "== went wrong:"; grep -ah -A3 "' ([0-9]*) panicked at \|^test result: FAILED" $T/log.* | cut -c1-300; grep -aL "^test result:" $T/log.* | while read f; do echo "no result:"; grep -a "^test .*::\|^valgrind:\|Process terminating" $f | cut -c1-200; tail -3 $f; done; }
[ -z "$bad" ] && [ "$all" = "$ok" ]
