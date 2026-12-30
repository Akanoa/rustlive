#!/usr/bin/env python3
"""Edits a function like somebody at work does, runs the tests with `rustlive hybrid . test` and with
`cargo test`, and compares: which tests fail, or that it does not compile, and how long each took.

    python3 projects/edits.py <folder of a crate, or a name in list.txt> [how many] [arguments for `cargo test`...]

The folder is changed and put back. The same number gives the same edits."""
import collections, glob, os, random, re, statistics, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUSTLIVE = os.environ.get('RUSTLIVE', os.path.join(ROOT, 'target', 'release', 'rustlive'))
LIMIT = int(os.environ.get('LIMIT', '120'))
SEED = os.environ.get('SEED', '1')
os.environ.setdefault('SQLX_OFFLINE', 'true')  # as in run.py

def swap(a, b): return lambda l: l.replace(a, b, 1) if a in l else None
def number(l): return re.sub(r'(?<![\w.#])(\d+)(?![\w.#])', lambda m: str(int(m[1]) + 1), l, count=1)
def text(l): return re.sub(r'"([^"\\{}]+)"', r'"\1x"', l, count=1)
def twice(l): return l + l if re.fullmatch(r'\s+(?!let|return|break|continue|use|\}|\)|\.|//).*[^,{(]\(.*\);\n', l) else None
def gone(l): return '\n' if re.fullmatch(r'\s+(?!let|return|use|\}|\)|\.|//|const|static).*\(.*\);\n', l) else None
def more(l): return l + re.match(r'\s*', l)[0] + '    let _more = 1;\n' if re.match(r'\s*(pub(\(.*\))? )?fn .*\{\n$', l) else None
def says(l): return l + re.match(r'\s*', l)[0] + '    let more = 2; eprintln!("here {}", more * 2);\n' if re.match(r'\s*(pub(\(.*\))? )?fn .*\{\n$', l) else None
def early(l): return re.sub(r'if (?!let)(.*) \{\n$', r'if !(\1) {\n', l) if re.match(r'\s*(\} else )?if (?!let)[^{]* \{\n$', l) and ' let ' not in l else None
KINDS = {'a line more': more, 'prints something': says, 'another number': number, 'another text': text, '== to !=': swap(' == ', ' != '), '!= to ==': swap(' != ', ' == '), '< to <=': swap(' < ', ' <= '), '> to >=': swap(' > ', ' >= '), '&& to ||': swap(' && ', ' || '), '|| to &&': swap(' || ', ' && '), '+ to -': swap(' + ', ' - '), 'true to false': swap('true', 'false'), 'false to true': swap('false', 'true'), 'if to if not': early, 'a call twice': twice, 'a call less': gone, 'Some to None': lambda l: re.sub(r'\bSome\((\w+)\)$', 'None', l.rstrip('\n')) + '\n' if re.search(r'^\s+Some\(\w+\)\n$', l) else None}

def places(f):
    """Lines inside of functions, as far as one can tell without a parser: indented, and before the tests."""
    l = re.split(r'#\[cfg\(test\)\]\s*(?:pub )?mod \w+ \{', open(f).read())[0].splitlines(True)
    inside, depth, at = [], 0, None
    for i, x in enumerate(l):
        if at is None and re.match(r'\s*(pub(\([^)]*\))? )?(const |async |unsafe )*fn ', x) and not re.search(r';\s*$', x): at = depth
        if at is not None and not re.match(r'\s*(//|#\[)', x): inside.append(i)
        depth += x.count('{') - x.count('}')
        if at is not None and depth <= at and '}' in x: at = None
    return l, inside

SHAKY = []

def run(cmd, cwd):
    t = time.time()
    try: r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=LIMIT)
    except subprocess.TimeoutExpired: subprocess.run(['pkill', '-f', os.path.join(os.path.realpath(cwd), 'target')]); return 'takes too long', time.time() - t, ''
    out = r.stdout + r.stderr; t = time.time() - t
    if re.search(r'^error(\[E\d+\])?: ', out, re.M) and not re.search(r'^error: test failed', out, re.M) or 'does not compile' in out: return 'does not compile', t, out
    # The interpreter notices that before the program ends.
    if re.search(r'has overflowed its stack|^stack overflow$', out, re.M): return 'the stack overflows', t, out
    # A test that takes the whole program down, and which of the others were done is another one each time.
    if out.count('\nrunning ') - bool(re.search(r'^\[rustlive\] (building the tests|with plain cargo)', out, re.M) and out.count('\nrunning ') > 1) > out.count('\ntest result: '): return 'the program ends', t, out
    failed = tuple(sorted(x for x in set(re.findall(r'^test (\S+) .*FAILED$', out, re.M)) if not any(s.fullmatch(x) for s in SHAKY)))
    return failed or ('fine' if r.returncode in (0, 101) else f'ended with {r.returncode}'), t, out

def again(a, b, live, cargo):
    """Some tests are not the same twice. Only what always fails here and never there is different."""
    of = lambda x: set() if x == 'fine' else set(x) if isinstance(x, tuple) else {x}
    l, c = [of(a[0])], [of(b[0])]
    for _ in range(6):
        l.append(of(live()[0])); c.append(of(cargo()[0]))
        here, there = set.intersection(*l) - set.union(*c), set.intersection(*c) - set.union(*l)
        if not here and not there: return a, (a[0], *b[1:])
    return (tuple(sorted(here)) or ('fine',), *a[1:]), (tuple(sorted(there)) or ('fine',), *b[1:])

def rest(d):
    """Between two edits, somebody thinks. That is when rustlive builds what plain cargo has done meanwhile."""
    try: import fcntl
    except ImportError: return
    at = os.path.realpath(d)
    for up in (at, os.path.dirname(at), os.path.dirname(os.path.dirname(at))):
        f = os.path.join(up, 'target', 'rustlive', 'later')
        if os.path.exists(f):
            with open(f) as f: fcntl.flock(f, fcntl.LOCK_EX)

def main():
    if len(sys.argv) < 2: sys.exit(__doc__)
    d, n, args = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 20, sys.argv[3:]
    if not os.path.isdir(d):
        sys.path.insert(0, os.path.join(ROOT, 'projects')); import run as projects
        global SHAKY; SHAKY = [projects.tests(k, d) for k in ('timed', 'broken')]; at = projects.fetch(projects.projects()[d])
        # With `insta`, a snapshot that is not right lets others fail that are compared at the same time.
        if d == 'tera' and '--' not in args: args += ['--', '--test-threads=1']
        d = at
    live, cargo = [RUSTLIVE, 'hybrid', '.', 'test', *args], ['cargo', 'test', *(args if any(a.startswith('--') for a in args) else ['--tests', *args])]
    files = [f for f in sorted(glob.glob(d + '/**/src/**/*.rs', recursive=True) if os.environ.get('ALL') else glob.glob(d + '/src/**/*.rs', recursive=True)) if not re.search(r'(^|/)(target|tests)/', os.path.relpath(f, d))]
    rnd, all_ = random.Random(SEED), []
    # Without `std` there is no `eprintln!`, and rustlive does not see that: its copy has one.
    if any(re.search(r'no_std', open(f).read()) for f in files if f.endswith('/lib.rs')): del KINDS['prints something']
    for f in files:
        l, inside = places(f)
        for i in inside:
            for k, g in KINDS.items():
                x = g(l[i])
                if x and x != l[i]: all_.append((k, f, i, x))
    by = collections.defaultdict(list)
    for x in all_: by[x[0]].append(x)
    print(f'{len(all_)} edits to choose from', flush=True)
    for c in (live, cargo):
        r = run(c, d); print(f'before: {" ".join(c[:4])}: {r[0] if isinstance(r[0], str) else str(len(r[0])) + " fail"}, {r[1]:.1f} s', flush=True)
        if r[0] == 'does not compile': sys.exit(r[2][-3000:])
    times, bad, built, why = ([], []), 0, 0, collections.Counter()
    for _ in range(n):
        k, f, i, x = rnd.choice(by[rnd.choice(sorted(by))])
        old = open(f).read(); l = old.splitlines(True); was, l[i] = l[i], x
        try:
            open(f, 'w').write(''.join(l)); a = run(live, d); rest(d); b = run(cargo, d)
            if a[0] != b[0]: a, b = again(a, b, lambda: (rest(d), run(live, d))[1], lambda: run(cargo, d))
        finally: open(f, 'w').write(old)
        rest(d)
        w = re.search(r'^\[rustlive\] (?:building the tests|with plain cargo this time): (.*)', a[2], re.M); b_ = bool(w) or ' can be edited live. Generated' in a[2]; built += b_
        if w: why[re.sub(r'^\S+: ', '', w[1])[:100]] += 1
        # The next edit starts from the source as it was.
        if b_: rest(d); run([RUSTLIVE, 'hybrid', '.', 'test', '--no-run', *args], d)
        same = a[0] == b[0]; bad += not same; times[0].append(a[1]); times[1].append(b[1])
        short = lambda r: r if isinstance(r, str) else f'{len(r)} fail'
        print(f'{"same     " if same else "DIFFERENT"} {a[1]:5.1f} s {b[1]:5.1f} s {"built" if b_ else "     "} {short(b[0]):17} {k}: {os.path.relpath(f, d)}:{i + 1} {w[1][:110] if w else ""}', flush=True)
        if not same: print(f'    rustlive: {short(a[0])}, cargo: {short(b[0])}\n    {was.strip()} -> {x.strip()}\n    rustlive: {list(a[0])[:6]}, cargo: {list(b[0])[:6]}', flush=True)
    m = statistics.median
    print(f'{n} edits, {bad} different, {n - built} without a build. Median: rustlive {m(times[0]):.1f} s, cargo {m(times[1]):.1f} s')
    for w, c in why.most_common(20): print(f'  {c} {w}')
    sys.exit(bad > 0)

main()
