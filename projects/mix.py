#!/usr/bin/env python3
"""Tests with some functions interpreted and the others compiled, in many random mixes.

    projects/mix.py PROGRAM [TIMES] [FILTER]

One function alone can be right, and all of them together too, while it takes a certain few to go
wrong: what one leaves behind is for another to find. PROGRAM is what rustlive built, for instance
the newest target/rustlive/target/debug/deps/tricky-*. The same number gives the same mix, so a
failure can be repeated, and `least.py` finds the few functions that it takes. What is in LIVE_SKIP
is compiled in all of them."""
import concurrent.futures as futures, os, random, re, subprocess, sys, tempfile

CORES = os.cpu_count() or 2


def mixes(keys, times, first=0):
    """What is left out, each time: from a tenth of the functions to nearly all of them."""
    for n in range(first, first + times):
        r = random.Random(n)
        yield n, sorted(k for k in keys if r.random() < (0.1, 0.3, 0.5, 0.7, 0.9)[n % 5])


def main():
    if len(sys.argv) < 2: return print(__doc__)
    program, times, only = os.path.abspath(sys.argv[1]), int((sys.argv[2:] or ['20'])[0]), sys.argv[3:]
    trace = tempfile.mktemp()
    def run(limit=600, tests=only, **env):
        try: return subprocess.run([program, *tests], env=dict(os.environ, LIVE_QUIET='1', RUST_TEST_THREADS='1', **env), capture_output=True, text=True, errors='replace', timeout=limit)
        except subprocess.TimeoutExpired: return None
    run(LIVE_TRACE=trace)
    keys = sorted(set(open(trace).read().split('\n')) - {''}); os.remove(trace)
    bad, why, again, always = {}, {}, set(), [k for k in os.environ.get('LIVE_SKIP', '').split(',') if k]
    def one(m):
        n, skip = m
        errors = tempfile.mktemp()
        r = run(LIVE='all', LIVE_SKIP=','.join(skip + always), LIVE_ERRORS=errors)
        if os.path.exists(errors): again.update(l.split(': ')[1] for l in open(errors, errors='replace') if l.startswith('again: ')); os.remove(errors)
        if r is None: return n, skip, ['too slow']
        failed = re.findall(r'(?m)^test (\S+) .*FAILED$', r.stdout)
        for t in failed: m = re.search(rf'---- {re.escape(t)} stdout ----\n(.*?)\n\n', r.stdout, re.S); why.setdefault(t, m[1].strip()[:400] if m else '')
        return n, skip, failed or ([] if r.returncode == 0 else [f'ended with {r.returncode}: ' + ' '.join(re.findall(r'(?m)^test (\S+) \.\.\. $', r.stdout)[-1:] + [r.stderr[-160:].strip()])])
    with futures.ThreadPoolExecutor(CORES) as pool:
        for n, skip, failed in pool.map(one, mixes(keys, times)):
            for t in failed: bad.setdefault(t, (n, skip))
    print(f'{len(keys)} functions, {times} mixes: ' + (f'{len(bad)} tests fail' if bad else 'all right') + (f', {len(again)} functions started over' if again else ''))
    for t, (n, skip) in sorted(bad.items()):
        f = os.path.join(tempfile.gettempdir(), 'mix-' + re.sub(r'\W+', '-', t)[:80])
        open(f, 'w').write(','.join(skip)); print(f'  {t}: mix {n}, left out: {f}\n    ' + why.get(t, '').replace('\n', '\n    '))
    sys.exit(bool(bad))


if __name__ == '__main__':
    main()
