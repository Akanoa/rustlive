#!/usr/bin/env python3
"""All tests of a crate, with a random part of its functions interpreted and the others compiled: values go back and
forth between the two in ways that no list of cases has. The same ones each time, so that it can be repeated.

    mixes.py DIR BINARY HOW_MANY [FIRST]

What the interpreter only finds out on the way starts over, compiled. That has to stay rare, and nothing may fail."""
import os, random, re, subprocess, sys, tempfile

at, exe, many, first = sys.argv[1], os.path.abspath(sys.argv[2]), int(sys.argv[3]), int((sys.argv[4:] or ['0'])[0])
keys = sorted(set(re.findall(r'r\.entries\.insert\("([^"]*)"\)', open(f'{at}/target/rustlive/app/src/__live/mod.rs').read())))
never = [k for k in os.environ.get('LIVE_SKIP', '').split(',') if k]
bad, again = 0, set()
for n in range(first, first + many):
    some = random.Random(n)
    skip = [k for k in keys if some.random() < (0.5, 0.2, 0.8)[n % 3]] + never
    log = tempfile.NamedTemporaryFile('r', errors='replace')
    r = subprocess.run([exe], cwd=at, env=dict(os.environ, LIVE='all', LIVE_QUIET='1', LIVE_SKIP=','.join(skip), LIVE_ERRORS=log.name), capture_output=True, text=True, errors='replace')
    again |= {l.split(': ')[1] for l in log.read().split('\n') if l.startswith('again: ')}
    if r.returncode or ' 0 failed' not in r.stdout:
        bad += 1; print(f'mix {n}: {len(skip)} of {len(keys)} compiled, exit code {r.returncode}')
        for t in re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)[:10]:
            m = re.search(rf'---- {re.escape(t)} stdout ----\n(.*?)\n\n', r.stdout, re.S); print(f'  {t}: {m[1][:400] if m else ""}')
        print(r.stderr[-400:])
if len(again) * 50 > len(keys): bad += 1; print('started over: ' + ' '.join(sorted(again)))
print(f'{many} mixes of {at}: ' + ('wrong' if bad else f'ok, {len(again)} of {len(keys)} functions started over'))
sys.exit(bad > 0)
