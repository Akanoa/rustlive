cd demo/tricky; ../../target/release/rustlive hybrid . test --lib --no-run > /tmp/build 2>&1; B=$(sed -n 's/.*Executable .*(\(.*\))$/\1/p' /tmp/build | tail -1)
export B LIVE=all LIVE_QUIET=1; T=threads::tests::t_at_once
go() { n=$1; shift; s=$SECONDS; timeout 1200 valgrind --error-limit=no "$@" > /tmp/v.$n 2>&1; echo "== $n: exit $? after $((SECONDS-s)) s, crashed $(grep -ac 'INTERNAL ERROR' /tmp/v.$n), free'd $(grep -ac "free'd" /tmp/v.$n), $(grep -a '^test result' /tmp/v.$n | cut -c1-50)"; }
O=threads::tests::t_one_by_one
go other --max-stackframe=100000000 --num-callers=30 $B --test-threads=1 --exact $O $T &
go nostacks --max-stackframe=100000000 --keep-stacktraces=none --num-callers=30 $B --test-threads=1 --exact $O $T &
wait
go few --max-stackframe=100000000 --num-callers=8 $B --test-threads=1 --exact $O $T &
go usual --num-callers=30 $B --test-threads=1 --exact $O $T &
wait
for n in other usual few nostacks; do grep -a -A200 "INTERNAL ERROR" /tmp/v.$n | head -26 | cut -c1-200; r=$(grep -a -o "running_tid=[0-9]*" /tmp/v.$n | cut -d= -f2); [ -n "$r" ] && grep -a -A45 "^Thread $r:" /tmp/v.$n | cut -c1-200; done
