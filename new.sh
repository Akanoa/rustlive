#!/usr/bin/env bash
# What nobody compiled yet: the functions of `demo/matrix` come in as an edit. The app was built with `unimplemented!()` in
# each of them, so there is no wrapper for anything that only they need, and rustc has said nothing about what is in them.
#
#     ./new.sh EVERY FROM     every EVERYth of them, from the one with number FROM: `./new.sh 10 3`
#     WHY=FILE ./new.sh ..    also writes what each one waits for, and says what is the most common
#
# The interpreter says of each one if it is sure. If so, what comes out has to be the same as from rustc. What it is not
# sure of waits for the compiler (here it never comes), and so does what needs something that is not compiled. That may be
# no more than a third. The folder is `target/new`.
cd "$(dirname "$0")"; ROOT=$PWD; every=${1:-10}; from=${2:-3}; D=$ROOT/target/new; T=$(mktemp -d)
export RUSTUP_TOOLCHAIN=${RUSTUP_TOOLCHAIN:-stable} CARGO_INCREMENTAL=0
mkdir -p $D/src $D/all/src $T/none; touch $T/none/busy
( cd demo/matrix; cp Cargo.toml Cargo.lock *.py *.txt $D/; cp src/kinds.rs src/main.rs $D/src/; cp Cargo.toml Cargo.lock $D/all/ )
( cd $D && rm -f src/c*.rs src/g*.rs && python3 open.py $every $from && python3 make.py $every $from ) || exit 1
cp $D/src/*.rs $D/all/src/; cp $D/src/*.rs $T/
python3 - $D/src <<'P'
import glob, sys
for f in glob.glob(sys.argv[1] + '/[cg]*.rs'):
    l = open(f).read().split('\n')
    # What gives an `impl Trait` would have to have a type.
    for n, s in enumerate(l):
        if s.startswith('pub fn ') and '-> impl ' not in s and not s.startswith('pub fn run(') and s.endswith('}'): l[n] = s[:s.index('{')] + '{ unimplemented!() }'
    open(f, 'w').write('\n'.join(l))
P
target/release/rustlive hybrid $D build > $T/build 2>&1; B=$D/target/rustlive/target/debug/matrix; [ -x $B ] || { tail -40 $T/build; exit 1; }
cp $T/*.rs $D/src/
LIVE_PATCH=$T/none LIVE_ERRORS=$T/errors LIVE_UNSURE=$T/unsure $B > $T/got 2> $T/log; code=$?; touch $T/errors $T/unsure
( cd $D/all; CARGO_PROFILE_DEV_DEBUG=0 cargo build -q 2>/dev/null; ./target/debug/matrix > $T/right 2>/dev/null )
python3 - $T $code <<'P'
import collections, os, re, sys
at, code = sys.argv[1:]
read = lambda name: open(f'{at}/{name}', errors='replace').read().split('\n')
lines = lambda name: dict(l.split('\t', 1) for l in read(name) if '\t' in l)
right, got, unsure = lines('right'), lines('got'), {l.split(': ')[0] for l in read('unsure')}
n, bad = collections.Counter(), []
for k, v in right.items():
    g = got.get(k); doubt = k.split(' [')[0] in unsure; sure = ' if it did not wait' if doubt else ', although it was sure'
    what = ('right, but not sure, so it waits' if doubt else 'right') if g == v else 'missing' if g is None else 'waits' if {'not', 'implemented'} <= set(re.findall(r'\w+', g)) else ('stuck halfway' if 'not supported' in g or 'supported' in g.split() else 'wrong') + sure
    n[what] += 1
    if what == 'missing' or not doubt and what not in ('right', 'waits'): bad.append((k, what, g, v))
print(f'{len(right)} functions that nobody compiled: ' + ', '.join(f'{c} {w}' for w, c in n.most_common()))
for k, what, g, v in bad[:40]: print(f'\n{k}: {what}\n  is     {(g or "")[:300]}\n  not    {v[:300]}')
if code != '0': print(f'it stopped: exit code {code}'); print('\n'.join(read('log')[-20:]))
if os.environ.get('WHY'):
    why = {}
    for l in read('unsure') + [x for l in read('errors') if not l.startswith('again: ') for x in re.split(r'; (?=[cg]\d+::)', l)]:
        if ': ' in l: k, w = l.split(': ', 1); why.setdefault(k, w)
    waits = sorted({f for k in right for f in [k.split(' [')[0]] if got.get(k) != right[k] or f in unsure})
    with open(os.environ['WHY'], 'a') as f: f.writelines(f'{k}\t{why.get(k, "?")}\n' for k in waits)
    for w, c in collections.Counter(re.sub(r'\.?\w+ of something new$', '_ of something new', why.get(k, '?'))[:90] for k in waits).most_common(40): print(f'{c:5} {w}')
enough = len(right) > 500 and n['waits'] * 3 < len(right)
if not enough: print('too few of them')
sys.exit(bool(bad) or code != '0' or not enough)
P
r=$?; rm -rf $T; exit $r
