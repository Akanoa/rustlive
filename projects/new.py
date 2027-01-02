#!/usr/bin/env python3
"""New code in real projects: how much of it runs at once?

    projects/new.py 10 7                 every 10th function of all projects, from the 7th
    projects/new.py 10 7 ron semver      of these
    projects/new.py 10 7 --part 1/4      a quarter of the projects
    projects/new.py 10 7 --why FILE ..   also writes what each function waits for

A project is compiled with `unimplemented!()` in these functions. Nobody has compiled anything for
what was in them, and rustc has said nothing about it. Then they come in, all as one edit, and the
tests run. There is no compiler: what rustlive is not sure of, or what needs a call that nobody
compiled, stays as it was, and the tests that need it fail with `not implemented`. A test that fails
in another way is an error: rustlive was sure, and it was wrong.
"""
import glob, os, re, shutil, subprocess, sys, tempfile
import run

# They see to it that little of the stack is used. Interpreted code needs more.
STACK = {'algorithms::histogram::test_left_nested_anchors_do_not_grow_the_stack', 'algorithms::histogram::test_scattered_changes_do_not_grow_the_stack',
         'value::ops::tests::test_repeated_seq_add_does_not_overflow_stack'}
ENV = dict(os.environ, CARGO_PROFILE_DEV_DEBUG='0', CARGO_PROFILE_TEST_DEBUG='0', CARGO_INCREMENTAL='0', RUSTFLAGS='--cap-lints=warn', RL_ASK='off')
ENV.setdefault('RUSTUP_TOOLCHAIN', 'stable')


def blank():
    to = os.path.join(run.ROOT, 'target', 'blank')
    subprocess.run(['cargo', 'build', '-q', '--release', '--target-dir', to], cwd=os.path.join(run.HERE, 'blank'), env=ENV, check=True)
    return os.path.join(to, 'release', 'blank')


def one(name, at, top, every, first, tool, why):
    """(at once, waiting because rustlive is not sure, waiting for something else, wrong)"""
    tmp = tempfile.mkdtemp(prefix='new-'); to = os.path.join(tmp, 'p')
    shutil.copytree(top, to, ignore=shutil.ignore_patterns('target', '.git'), symlinks=True)
    here = os.path.normpath(os.path.join(to, os.path.relpath(at, top)))
    src = [f for f in sorted(glob.glob(here + '/src/**/*.rs', recursive=True)) if '/tests/' not in f and not f.endswith(('tests.rs', 'build.rs'))]
    had = {f: open(f).read() for f in src}
    subprocess.run([tool, every, first, *src], stdout=subprocess.DEVNULL, check=True)
    kind = '--lib' if os.path.exists(here + '/src/lib.rs') else '--bins'
    r = subprocess.run([run.RUSTLIVE, 'hybrid', '.', 'test', '--no-run', kind], cwd=here, env=ENV, capture_output=True, text=True)
    built = re.findall(r'Executable unittests .*\((.*)\)', r.stderr + r.stdout)
    if r.returncode or not built:
        print(f'{name}: not built\n' + '\n'.join((r.stderr + r.stdout).split('\n')[-20:])); shutil.rmtree(tmp); return None
    for f, t in had.items(): open(f, 'w').write(t)
    os.mkdir(tmp + '/none'); open(tmp + '/none/busy', 'w').close()
    env = dict(ENV, LIVE_PATCH=tmp + '/none', LIVE_SURE='1', LIVE_ERRORS=tmp + '/errors')
    try: out = subprocess.run([os.path.join(here, built[-1]), '--test-threads=1', '--nocapture'], cwd=here, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=600).stdout
    except subprocess.TimeoutExpired as t: out = (t.stdout or b'').decode(errors='replace')
    left = {}; said = open(tmp + '/errors', errors='replace').read() if os.path.exists(tmp + '/errors') else ''
    for l in re.findall(r'needs a rebuild: (.*)', out) + [l for l in said.split('\n') if not l.startswith('again: ')]:
        for k, w in re.findall(r'(?:^|; )([\w.@:#]+::[\w@#]+|[\w.@#]+): (.*?)(?=; [\w.@:#]+: |$)', l): left.setdefault(k, w)
    went = set(re.findall(r'\[live\] ([\w.@:#]+): updated', out)) - set(left)
    wrong = []
    for t in re.findall(r'(?m)^    (\S+::\S+)$', out.rsplit('\nfailures:\n', 1)[-1]):
        b = re.search(r"thread '" + re.escape(t) + r"' [^\n]*\n(.*?)(?=\n\[live\]|\nnote|\nFAILED|\ntest )", out, re.S); b = b[0] if b else ''
        if 'not implemented' not in b and t not in STACK: wrong.append((t, b.replace('\n', ' ')[:400]))
    unsure = sum('does something new' in w for w in left.values())
    print(f'{name}: {len(went)} at once, {unsure} wait because it is not sure, {len(left) - unsure} wait for something that is not compiled' + (f', {len(wrong)} tests are WRONG' if wrong else ''), flush=True)
    for t, b in wrong: print(f'  {t}\n    {b}', flush=True)
    if why:
        with open(why, 'a') as f: f.writelines(f'{name}\t{k}\t{w}\n' for k, w in sorted(left.items())); f.writelines(f'{name}\t{k}\t-\n' for k in sorted(went))
    shutil.rmtree(tmp); return len(went), unsure, len(left) - unsure, len(wrong)


def main():
    a = sys.argv[1:]; take = lambda n: a.pop(a.index(n) + 1) if n in a else None
    part, why = take('--part'), take('--why'); a = [x for x in a if not x.startswith('--')]
    every, first, all_ = a[0], a[1], run.projects()
    # Those have no tests of their own in `src`, or need more than that.
    names = a[2:] or [n for n in all_ if n not in ('exercism', 'zero2prod', 'getopts', 'semver', 'serde_json')]
    if part: i, n = map(int, part.split('/')); names = names[i - 1::n]
    tool, total = blank(), [0, 0, 0, 0]
    for n in names:
        at, top = (n, n) if os.path.isdir(n) else (run.fetch(all_[n]), os.path.join(run.WORK, n))
        r = one(os.path.basename(n), os.path.abspath(at), os.path.abspath(top), every, first, tool, why)
        if r is None: total[3] += 1
        else: total = [x + y for x, y in zip(total, r)]
    print(f'{sum(total[:3])} functions that nobody compiled: {total[0]} at once, {total[1]} wait because it is not sure, {total[2]} wait for something that is not compiled, {total[3]} errors')
    sys.exit(bool(total[3]))


main()
