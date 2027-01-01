cd demo/tricky; ../../target/release/rustlive hybrid . test --lib --no-run > /tmp/build 2>&1; B=$(sed -n 's/.*Executable .*(\(.*\))$/\1/p' /tmp/build | tail -1)
export B LIVE=all LIVE_QUIET=1; T=threads::tests::t_at_once
go() { n=$1; shift; s=$SECONDS; timeout 1200 valgrind --error-limit=no "$@" > /tmp/v.$n 2>&1; echo "== $n: exit $? after $((SECONDS-s)) s, crashed $(grep -ac 'INTERNAL ERROR' /tmp/v.$n), free'd $(grep -ac "free'd" /tmp/v.$n), $(grep -a '^test result' /tmp/v.$n | cut -c1-50)"; }
go same --max-stackframe=100000000 --num-callers=30 $B --test-threads=1 --exact $T &
go nostacks --max-stackframe=100000000 --keep-stacktraces=none --num-callers=30 $B --test-threads=1 --exact $T & 
wait
go other --max-stackframe=100000000 --num-callers=30 $B --test-threads=1 --exact threads::tests::t_one_by_one $T &
go usual --num-callers=30 $B --test-threads=1 --exact $T &
wait
grep -a -A200 "INTERNAL ERROR" /tmp/v.same | head -40; echo ...; r=$(grep -a -o "running_tid=[0-9]*" /tmp/v.same | cut -d= -f2); grep -a -A45 "^Thread $r:" /tmp/v.same | cut -c1-200; lscpu | grep -i "model name"
