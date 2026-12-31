#!/usr/bin/env bash
# Edits three crates of a workspace while the program runs, and looks at what it prints.
shopt -u patsub_replacement 2>/dev/null
cd "$(dirname "$0")"; export RUSTFLAGS=; mkdir -p target
A=app/src/lib.rs; G=goods/src/item.rs; S=store/src/lib.rs; T=goods/Cargo.toml
a=$(cat $A); g=$(cat $G); s=$(cat $S); t=$(cat $T)
back() { printf '%s\n' "$a" > $A; printf '%s\n' "$g" > $G; printf '%s\n' "$s" > $S; printf '%s\n' "$t" > $T; }
set -m; ../../target/release/rustlive hybrid . run > target/out.txt 2> target/err.txt & P=$!
trap 'back; kill -9 -- -$P 2>/dev/null' EXIT
bad=0
sees() { local t=${EPOCHREALTIME/[.,]/}; for i in $(seq ${2:-4500}); do tail -n 2 target/out.txt | grep -q "$1" && { echo "$(( (${EPOCHREALTIME/[.,]/}-t)/1000 )) ms"; return; }; kill -0 $P 2>/dev/null || break; sleep .01; done; echo "NEVER, but: $(tail -n 1 target/out.txt)"; return 1; }
B='format!("start {} {}", n + 7, names(&s))'
# app NAME EXPRESSION PATTERN: what `text` in the program gives
app() { printf '%s\n' "${a/"$B"/$2}" > $A; printf '%-52s' "$1"; sees "$3" || bad=1; }
# Elsewhere code cannot be added to a running program: it is built again instead.
patches() { [ "$(uname -sm)" = "Linux x86_64" ]; }
no_rebuild() { ! patches || [ "$(grep -c "building the new version" target/err.txt)" = "$1" ] || { echo "it was rebuilt, which none of these need"; grep "needs a rebuild\|not possible" target/err.txt | cut -c1-200; bad=1; }; }
printf '%-52s' "the first build"; sees "^start 14 tea,cup,pot,jar" 30000 || { cat target/err.txt; exit 1; }
app "fields of a type of another crate"              's.iter().map(|i| format!("{}={}", i.name, i.price)).collect::<Vec<_>>().join(" ")'  '^tea=100 cup=200 pot=300 jar=400'
app "its variants, under another name"               's.iter().filter(|i| matches!(i.kind, Sort::Sale(n) if n > 1)).map(|i| i.name.clone()).collect::<String>()' '^cup$'
app "two types of the same name"                     'format!("{} {}", Config::default().currency, store::Config::default().currency)' '^EUR 0'
app "making one of them"                             'format!("made {:?}", Config { currency: "x".into(), digits: n as usize })' '^made Config { currency: "x", digits: 7 }'
app "a function there that nobody called"            'format!("sum {}", s.sum())'                       '^sum 650'
# Only noticed when it happens. That one call fails, and the next one is right.
app "a type that compares in its own way"            'format!("equal {}", Code("a".into()) == Code("A".into()))' '^equal true'
printf '%s\n' "$a" > $A; sees "^start 14" > /dev/null
app "a macro of another crate"                       'format!("worth {}", worth(&s))'         '^worth 670 7'
printf '%s\n' "${g/'n / 10 * 10'/'n'}" > $G; printf '%-52s' "a function that this macro uses"; sees "^worth 678 7" || bad=1
printf '%s\n' "${g/'n += $e;'/'n += $e * 2;'}" > $G; printf '%-52s' "and the macro itself"; sees "^worth 1350 7" || bad=1
printf '%s\n' "$g" > $G; sees "^worth 670" > /dev/null
app "prices"                                         'format!("pay {}", s.pay("tea").unwrap())'         '^pay 100'
printf '%s\n' "${g/'Kind::Plain => self.price,'/'Kind::Plain => self.price + 5,'}" > $G; printf '%-52s' "an edit two crates below"; sees "^pay 105" || bad=1
printf '%s\n' "${s/'Ok(self.find(name)?.pay())'/'Ok(self.find(name)?.pay() * 2)'}" > $S; printf '%-52s' "and one in between"; sees "^pay 210" || bad=1
printf '%s\n' "$g" > $G; printf '%-52s' "the first one taken back"; sees "^pay 200" || bad=1
printf '%s\n' "$s" > $S; printf '%-52s' "and the other"; sees "^pay 100" || bad=1
no_rebuild 0
# A new field, first of all of them. The old program must not take part of this for the new one.
g2=${g/'pub struct Item { pub name'/'pub struct Item { pub size: u32, pub name'}; g2=${g2/'Item { name: name.to_string()'/'Item { size: 77, name: name.to_string()'}
printf '%s\n' "$g2" > $G; sleep .3; : > target/seen.txt; n=$(wc -l < target/out.txt)
app "a new field in a type that all of them know"    'format!("size {}", s.iter().next().unwrap().size)' '^size 77'
tail -n +$n target/out.txt | grep -Ev '^(pay 100|size 77)$' | sort | uniq -c | head -3 | grep . && { echo "  the old program printed this"; bad=1; }
[ "$(grep -c "^thread .* panicked" target/err.txt)" -le 1 ] || { echo "  something panicked"; grep -A2 panicked target/err.txt; bad=1; }
no_rebuild 1
k=$(grep -c "new version after" target/err.txt); printf '%s\n# changed\n' "$t" > $T; printf '%-52s' "a Cargo.toml"; for i in $(seq 6000); do [ "$(grep -c "new version after" target/err.txt)" -gt $k ] && { echo "rebuilt"; break; }; sleep .01; done; sees "^size 77" > /dev/null || bad=1
no_rebuild 2
exit $bad
