#!/usr/bin/env bash
# The same as plain cargo, and edits, for a program without a library.
shopt -u patsub_replacement 2>/dev/null
cd "$(dirname "$0")"; F=crates/core/main.rs; G=crates/core/parts/mod.rs; O=$(cat $F); Q=$(cat $G); export RUSTFLAGS=; R=../../target/release/rustlive; mkdir -p target
bad=0
cargo run -q -- once > target/plain.txt 2>/dev/null; a=$?; $R hybrid . run -- once > target/once.txt 2> target/err.txt; b=$?
printf '%-44s' "what it prints and returns"; [ "$a $(cat target/plain.txt)" = "$b $(cat target/once.txt)" ] && echo same || { echo "DIFFERENT: $b $(cat target/once.txt)"; bad=1; }
printf '%-44s' "its tests"; $R hybrid . test 2>&1 | grep -m1 "^test result" | grep "ok. 1 passed" || { echo "NOT ok"; bad=1; }
set -m; $R hybrid . run > target/out.txt 2> target/err.txt & P=$!
trap 'printf "%s\n" "$O" > $F; printf "%s\n" "$Q" > $G; kill -9 -- -$P 2>/dev/null' EXIT
sees() { local t=${EPOCHREALTIME/[.,]/}; for i in $(seq ${2:-1500}); do tail -n 2 target/out.txt | grep -q "$1" && { echo "$(( (${EPOCHREALTIME/[.,]/}-t)/1000 )) ms"; return; }; kill -0 $P 2>/dev/null || break; sleep .01; done; echo "NEVER, but: $(tail -n 1 target/out.txt)"; return 1; }
edit() { printf '%s\n' "$4" "${O/'format!("start {}", secret(&Known { a: n }))'/$2}" > $F; printf '%-44s' "$1"; sees "$3" || bad=1; }
printf '%-44s' "the first build"; sees "^start 14 <solo>" 20000 || exit 1
edit "only the text"                    'format!("one {n}")'                                                  '^one 7'
printf '%s\n' "${Q/<\{\}>/[\{\}]}" > $G; printf '%-44s' "a method in another file"; sees "^one 7 \[solo\]" || bad=1
edit "a call that nobody made before"   'format!("add {:?}", n.checked_add(1))'                              '^add Some(8)'
edit "what the interpreter cannot do"   'format!("wide {}", (1u128 << 100) + secret(&Known { a: n }) as u128)' '^wide 1267650600228229401496703205390'
edit "something new for a thread"       'std::thread::spawn(move || format!("spawned {n}")).join().unwrap()'  '^spawned 7'
[ "$(uname -sm)" != "Linux x86_64" ] || [ "$(grep -c "building the new version" target/err.txt)" = 0 ] || { echo "it was rebuilt, which none of these need"; grep "needs a rebuild\|not possible" target/err.txt | cut -c1-200; bad=1; }
exit $bad
