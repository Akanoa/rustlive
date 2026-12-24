#!/bin/bash
# Compare rustlive with real rustc output, byte for byte.
cd "$(dirname "$0")/demo"; R=../target/release/rustlive
for f in misc cpu; do rustc --edition 2021 -A warnings -O $f.rs -o /tmp/$f.bin && /tmp/$f.bin > /tmp/$f.n 2>/tmp/$f.nt; $R run $f.rs > /tmp/$f.r 2>/tmp/$f.rt; diff /tmp/$f.n /tmp/$f.r > /tmp/$f.d && echo "$f: same" || { echo "$f: DIFFERENT"; head -20 /tmp/$f.d; grep -v "^[a-z]* [0-9.]*$" /tmp/$f.rt; }; done
(cd calc && cargo run -q 2>/dev/null) > /tmp/calc.n; $R run calc/src/main.rs > /tmp/calc.r; diff /tmp/calc.n /tmp/calc.r && echo "calc: same"
$R test calc/src/main.rs
