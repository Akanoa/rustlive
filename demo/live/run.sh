#!/usr/bin/env bash
# Edits a running program, again and again, and looks at what it prints.
shopt -u patsub_replacement 2>/dev/null
cd "$(dirname "$0")"; F=src/lib.rs; O=$(cat $F); export RUSTFLAGS=; mkdir -p target
set -m; ../../target/release/rustlive hybrid . run > target/out.txt 2> target/err.txt & P=$!
trap 'printf "%s\n" "$O" > $F; kill -9 -- -$P 2>/dev/null' EXIT
patches() { [ "$(uname -sm)" = "Linux x86_64" ]; }
bad=0
# Built again, the program starts to count again.
patches && K="[1-9]" || K="[0-9]"
# sees PATTERN: waits until the program prints it
sees() { local t=${EPOCHREALTIME/[.,]/}; for i in $(seq ${2:-1500}); do tail -n 6 target/out.txt | grep -q "$1" && { echo "$(( (${EPOCHREALTIME/[.,]/}-t)/1000 )) ms"; return; }; kill -0 $P 2>/dev/null || break; sleep .01; done; echo "NEVER, but: $(tail -n 1 target/out.txt)"; return 1; }
# edit NAME EXPRESSION PATTERN [ITEMS that are new in the file]
edit() { printf '%s\n' "$4" "${O/'format!("start {}", secret(&Known { a: n }))'/$2}" > $F; printf '%-44s' "$1"; sees "$3" || bad=1; }
printf '%-44s' "the first build"; sees "^start 14" 20000 || exit 1
edit "a counter inside of the function"       'format!("apart {apart}")'                                                '^apart 0$'
edit "only the text"                          'format!("one {n}")'                                                      '^one 7'
edit "a call that nobody made before"         'format!("add {}", counter::add())'                                       '^add 1[1-9][0-9]'
edit "another one, that sees the same number" 'format!("look {}", counter::look())'                                     "^look 1$K[0-9]"
edit "the same for data of a thread"          'format!("here {}", counter::here::add())'                                "^here 5$K[0-9]"
edit "and another one"                        'format!("mine {}", counter::here::look())'                               "^mine 5$K[0-9]"
edit "what the interpreter cannot do"         'format!("wide {}", (1u128 << 100) + secret(&Known { a: n }) as u128)'     '^wide 1267650600228229401496703205390'
edit "that counter, in a function compiled alone" 'format!("still {}", apart as i128 * (1i128 << 90))'                   '^still 0$'
edit "something new for a thread"             'std::thread::spawn(move || format!("spawned {n}")).join().unwrap()'       '^spawned 7'
N='#[derive(Debug)] struct New { a: u32 }'; H='fn new(a: u32) -> New { New { a } }'
edit "a new type for a function of a library"  'counter::show(New { a: n })'                                              '^New { a: 7 }'        "$N"
edit "and a new helper that makes it"          'counter::show(new(n + 1))'                                                '^New { a: 8 }'        "$N $H"
edit "only the helper changed"                 'counter::show(new(n + 1))'                                                '^New { a: 80 }'       "$N ${H/New { a \}/New { a: a * 10 \}}"
M='#[derive(Debug)] struct More { a: u32 }'
edit "a new type for a method that is in use"  'counter::out().put(More { a: n })'                                        '^More { a: 7 }'       "$M"
edit "the same with another value"             'counter::out().put(More { a: n + 1 })'                                    '^More { a: 8 }'       "$M"
# What the interpreter finds out on the way: nobody noticed that it tried, so it starts over compiled.
again() { printf '%s\n' "${O/"$2"/$3}" > $F; printf '%-44s' "$1"; sees "$4" || bad=1; }
again "a value without an order"               'Pair(1.0, 2.0) <'  'Pair(f64::NAN, n as f64) <'  '^calm 7 false'
again "the same with a type parameter"         '"any {a:?} {}", a < b'  '"any {a:?} {:?}", [&a, &b].iter().max_by(|x, y| x.partial_cmp(y).unwrap())'  '^any 1.0 Some(2.0)'
# Whoever writes fast saves again while the last edit is still being compiled.
for i in 1 2 3; do
  printf '%s\n' "${O/'format!("start {}", secret(&Known { a: n }))'/"std::thread::spawn(move || format!(\"first $i {n}\")).join().unwrap()"}" > $F; sleep .1
  edit "two edits in a row, $i"                    "format!(\"second $i {:?}\", std::time::Duration::from_millis($i).checked_div($i))"   "^second $i Some(1ms)"
done
# A call that fails halfway is a call that somebody waits for. Where nothing can be compiled for the
# running program, an edit that is not certain is tried, and one that changed something cannot start over.
! patches || [ "$(grep -c "^failed" target/out.txt)" = 0 ] || { echo "some calls failed"; grep "not supported" target/err.txt | sort -u | cut -c1-200; bad=1; }
! patches || [ "$(grep -c "building the new version" target/err.txt)" = 0 ] || { echo "it was rebuilt, which none of these need"; grep "needs a rebuild\|not possible" target/err.txt | cut -c1-200; bad=1; }
printf '%s\n' "${O/'pub a: u32 }'/'pub a: u32, pub b: u8 }'}" | sed 's/start {}", secret(&Known { a: n })/size {}", std::mem::size_of::<Known>()/' > $F; printf '%-44s' "a type that compiled code knows"; sees "^size 8" || bad=1
exit $bad
