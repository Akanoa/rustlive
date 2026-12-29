#!/usr/bin/env python3
"""Real projects, function by function. Nothing in them was written for rustlive.

    projects/run.py ron                every function of ron that its tests reach, interpreted alone
    projects/run.py ron semver         several projects
    projects/run.py --part 1/3 ron     a third of its functions
    projects/run.py --only parse ron   functions with this in their name
    projects/run.py --save ron         take what comes out for what is expected from now on
    projects/run.py --collect DIR      the same, with the results that the jobs on GitHub kept
    projects/run.py --jobs             the matrix for GitHub

A project is compiled once. Then each function is interpreted on its own, with everything else
compiled, and the tests that reach it run. What comes out is compared with `results/`:

    right     the tests pass
    again     it got stuck, started over as compiled code, and the tests pass
    refused   not interpreted: an edit of it would be compiled
    slow      the tests did not end in time, or measure time themselves
    fails     it stopped halfway, or a test failed

Then every test runs once more, alone, with everything interpreted that can be, and three times with
a random part of that: some things only go wrong if certain functions are, and certain others not.
In `results/` these are the lines with `all at once`, and only those that are not right. `least.py`
finds the few functions that it takes.

It is an error if a function or a test `fails` that did not before, or if a function is `refused`
that was interpreted. This needs x86-64 Linux, Python 3 and git, and for zero2prod also
clang, lld, a Postgres and a Redis, see `.github/workflows/projects.yml`. The folder is `target/projects`."""
import collections, concurrent.futures as futures, contextlib, glob, json, os, random, re, shutil, subprocess, sys, tempfile, threading, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
WORK = os.path.join(ROOT, 'target', 'projects')
RUSTLIVE = os.environ.get('RUSTLIVE', os.path.join(ROOT, 'target', 'release', 'rustlive'))
CORES = os.cpu_count() or 2
MIXES = int(os.environ.get('MIXES', '3'))
LIMIT = int(os.environ.get('LIMIT', '30'))  # seconds for the tests of one function in one program, or twice what they take by themselves
KINDS = ('right', 'again', 'refused', 'slow', 'fails')
ALL = 'all at once'
ENV = dict(os.environ, LIVE_QUIET='1')
ENV.setdefault('RUSTUP_TOOLCHAIN', 'stable')  # and not what a project asks for
ENV.setdefault('SQLX_OFFLINE', 'true')  # what its queries give is in the repository of zero2prod


class Folder:
    """Who works in it: many at a time, or one alone. Tests may write files into it, with the same names."""
    def __init__(self): self.free, self.busy, self.waiting = threading.Condition(), 0, 0

    @contextlib.contextmanager
    def use(self, alone):
        with self.free:
            self.waiting += alone
            self.free.wait_for(lambda: self.busy == 0 if alone else self.busy >= 0 and not self.waiting)
            self.waiting -= alone
            self.busy = -1 if alone else self.busy + 1
        try: yield
        finally:
            with self.free:
                self.busy = 0 if alone else self.busy - 1
                self.free.notify_all()


MINE = threading.local()  # .alone: this thread wants nobody else in the folder


def projects():
    lines = [l.split() for l in open(os.path.join(HERE, 'list.txt')) if l.strip() and not l.startswith('#')]
    return {l[0]: dict(name=l[0], url=l[1], commit=l[2], folder=l[3], parts=int(l[4])) for l in lines}


def tests(kind, name):
    """What `tests.txt` says about the tests of a project."""
    l = [l.split() for l in open(os.path.join(HERE, 'tests.txt')) if l.strip() and not l.startswith('#')]
    return re.compile('|'.join(t for k, n, t in l if (k, n) == (kind, name)) or '(?!)')


def sh(command, cwd, **more):
    return subprocess.run(command, cwd=cwd, env=ENV, capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, **more)


def must(command, cwd):
    r = sh(command, cwd)
    if r.returncode:
        sys.exit(f'{" ".join(command)}\n{r.stdout[-2000:]}\n{r.stderr[-4000:]}')
    return r


def fetch(p):
    at = os.path.join(WORK, p['name'])
    if not os.path.isdir(os.path.join(at, '.git')):
        os.makedirs(at, exist_ok=True)
        must(['git', 'init', '-q'], at)
        must(['git', 'remote', 'add', 'origin', p['url']], at)
    if sh(['git', 'rev-parse', 'HEAD'], at).stdout.strip() != p['commit']:
        must(['git', 'fetch', '-q', '--depth', '1', 'origin', p['commit']], at)
        must(['git', 'checkout', '-q', '--detach', p['commit']], at)
    if p['name'] == 'exercism':
        return exercises(at)
    # Those without a lock file of their own would get other dependencies every week.
    lock = os.path.join(HERE, 'locks', p['name'] + '.lock')
    if os.path.exists(lock):
        shutil.copy(lock, os.path.join(at, 'Cargo.lock'))
    return os.path.normpath(os.path.join(at, p['folder']))


def exercises(at):
    """A workspace out of the exercises, each with its example solution."""
    to, names = os.path.join(at, 'all'), []
    shutil.rmtree(os.path.join(to, 'src'), ignore_errors=True)
    for x in sorted(os.listdir(os.path.join(at, 'exercises', 'practice'))):
        d, o = os.path.join(at, 'exercises', 'practice', x), os.path.join(to, x)
        example = os.path.join(d, '.meta', 'example.rs')
        if not os.path.exists(example) or x == 'doubly-linked-list':  # it is about raw pointers
            continue
        shutil.rmtree(o, ignore_errors=True)
        shutil.copytree(d, o, ignore=shutil.ignore_patterns('.docs', '.gitignore', '.approaches', '.articles'))
        shutil.copy(example, os.path.join(o, 'src', 'lib.rs'))
        toml = os.path.join(d, '.meta', 'Cargo-example.toml')
        if os.path.exists(toml):
            shutil.copy(toml, os.path.join(o, 'Cargo.toml'))
        for t in glob.glob(os.path.join(o, 'tests', '*.rs')):
            s = re.sub(r'(?m)^\s*#\[ignore.*\]\n', '', open(t).read())
            open(t, 'w').write(s)
        names.append((x, re.search(r'(?m)^name\s*=\s*"(.*)"', open(os.path.join(o, 'Cargo.toml')).read())[1]))
    os.makedirs(os.path.join(to, 'src'))
    open(os.path.join(to, 'src', 'main.rs'), 'w').write('fn main() {}\n')
    with open(os.path.join(to, 'Cargo.toml'), 'w') as f:
        f.write('[package]\nname = "exercism"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n')
        f.writelines(f'{n} = {{ path = "{x}" }}\n' for x, n in names)
        f.write('\n[workspace]\nmembers = [' + ', '.join(f'"{x}"' for x, _ in names) + ']\n')
    shutil.copy(os.path.join(HERE, 'locks', 'exercism.lock'), os.path.join(to, 'Cargo.lock'))
    return to


class Project:
    def __init__(self, p):
        self.name, self.dir = p['name'], fetch(p)
        self.timed, self.broken = tests('timed', self.name), tests('broken', self.name)
        self.tmp = os.path.join(WORK, 'tmp')
        os.makedirs(self.tmp, exist_ok=True)
        # The generator may have changed since: ask rustc again about all of it.
        for up in ('', '/..', '/../..'):
            for f in glob.glob(self.dir + up + '/target/rustlive/crates/*/rejected.txt'):
                os.remove(f)
        begin = time.time()
        r = must([RUSTLIVE, 'hybrid', '.', 'build'], self.dir)
        said = [l for l in r.stderr.splitlines() if re.match(r'\[rustlive\] \d', l)]
        print(f'{self.name}: {said[0][11:] if said else "built"}, {time.time() - begin:.0f} s', flush=True)
        more = ['--workspace'] if self.name == 'exercism' else []
        r = must([RUSTLIVE, 'hybrid', '.', 'test', '--no-run', '--message-format=json', '--tests', *more], self.dir)
        self.programs = {}
        for line in r.stdout.splitlines():
            try: j = json.loads(line)
            except ValueError: continue
            if j.get('executable') and j.get('profile', {}).get('test'):
                src = j['target']['src_path'].replace('/target/rustlive/app', '')
                self.programs[j['target']['name'] + '@' + os.path.relpath(src, self.dir)] = (j['executable'], os.path.dirname(j['manifest_path']))
        if not self.programs:
            sys.exit(f'{self.name}: no tests\n{r.stderr[-2000:]}')
        self.folders = {cwd: Folder() for exe, cwd in self.programs.values()}

    def run(self, program, tests, limit, **env):
        exe, cwd = self.programs[program]
        # Several run at the same time, and their tests may all write to `/tmp/test.txt`.
        with self.folders[cwd].use(getattr(MINE, 'alone', False)), tempfile.TemporaryDirectory(dir=self.tmp) as own:
            try: return subprocess.run([exe, '--exact', *tests], cwd=cwd, env=dict(ENV, TMPDIR=own, **env), capture_output=True, text=True, errors='replace', stdin=subprocess.DEVNULL, timeout=limit)
            except subprocess.TimeoutExpired: return None

    def reached(self):
        """Function -> program -> the tests that get there. Tests that fail without rustlive's help do not count."""
        todo = [(x, l[:-6]) for x, (exe, cwd) in self.programs.items() for l in sh([exe, '--list'], cwd).stdout.splitlines() if l.endswith(': test') and not self.broken.fullmatch(l[:-6])]
        self.takes = {}
        def one(n):
            f = os.path.join(self.tmp, f'{self.name}-trace-{n}')
            t = time.time()
            r = self.run(todo[n][0], [todo[n][1]], 120, LIVE_TRACE=f)
            self.takes[todo[n]] = time.time() - t
            l = set(open(f).read().split('\n')) - {''} if os.path.exists(f) else set()
            if os.path.exists(f): os.remove(f)
            return l if r is not None and r.returncode == 0 else None
        reach, bad, self.good = collections.defaultdict(lambda: collections.defaultdict(list)), 0, []
        with futures.ThreadPoolExecutor(CORES) as pool:
            for (x, t), l in zip(todo, pool.map(one, range(len(todo)))):
                if l is None: bad += 1
                elif l: self.good.append((x, t, sorted(l)))
                for k in l or (): reach[k][x].append(t)
        print(f'{self.name}: {len(todo)} tests in {len(self.programs)} programs, {bad} of them fail or are left out by themselves, {len(reach)} functions reached', flush=True)
        return reach

    def alone(self, key, reach):
        """(what came out, why)"""
        log = os.path.join(self.tmp, f'{self.name}-errors-{abs(hash(key))}')
        failed, stuck, again, slow = [], [], [], False
        for x, tests in reach[key].items():
            if os.path.exists(log): os.remove(log)
            # Sixty of them say enough.
            tests = tests[::max(1, len(tests) // 60)]
            r = self.run(x, tests, max(LIMIT, 2 * sum(self.takes[x, t] for t in tests)), LIVE='only:' + key, LIVE_ERRORS=log)
            said = open(log).read().splitlines() if os.path.exists(log) else []
            if os.path.exists(log): os.remove(log)
            if any(l.startswith('refused: ') for l in said) or r is not None and r.returncode == 9:
                return 'refused', (said or [''])[0]
            again += [l for l in said if l.startswith('again: ')]
            stuck += [l for l in said if not l.startswith('again: ')]
            if r is None: slow = True; continue
            failed += re.findall(r'(?m)^test (\S+) .*FAILED$', r.stdout)
            if r.returncode not in (0, 101): failed.append(f'{x} ended with {r.returncode}: {r.stderr[-200:]}')
        if stuck: return 'fails', stuck[0]
        # Right, but not as fast as the test wants it.
        if failed and all(self.timed.fullmatch(t) for t in failed): return 'slow', failed[0]
        if failed: return 'fails', failed[0]
        return ('slow', '') if slow else ('again', again[0]) if again else ('right', '')


    def at_once(self, x, test, keys):
        """A test with everything interpreted that can be, and then with a part of that in a few random mixes."""
        first = self.mix(x, test, [])
        for n in range(MIXES if first[0] in ('right', 'again') else 0):
            # The same each time, so that it can be repeated.
            some = random.Random(f'{x} {test} {n}')
            skip = [k for k in keys if some.random() < (0.5, 0.2, 0.8)[n % 3]]
            if not 0 < len(skip) < len(keys): continue
            r = self.mix(x, test, skip)
            if r[0] == 'fails': return r[0], f'{r[1][:300]} [with LIVE_SKIP={",".join(skip)}]'
        return first

    def mix(self, x, test, skip):
        log = os.path.join(self.tmp, f'{self.name}-all-{abs(hash((x, test, *skip)))}')
        r = self.run(x, [test], 2 * LIMIT, LIVE='all', LIVE_ERRORS=log, LIVE_SKIP=','.join(skip))
        said = open(log).read().splitlines() if os.path.exists(log) else []
        if os.path.exists(log): os.remove(log)
        again, stuck = [l for l in said if l.startswith('again: ')], [l for l in said if not l.startswith(('again: ', 'refused: '))]
        if r is None: return 'slow', ''
        if r.returncode or stuck:
            why = stuck or re.findall(r'panicked at .*\n.*', r.stdout + r.stderr) or [f'ended with {r.returncode}: {r.stderr[-200:]}']
            return ('slow' if self.timed.fullmatch(test) and not stuck else 'fails'), why[0]
        return ('again', again[0]) if again else ('right', '')


def expected(name):
    f = os.path.join(HERE, 'results', name + '.txt')
    if not os.path.exists(f): return None
    return {k: v for v, k in (l.rstrip('\n').split(' ', 1) for l in open(f) if not l.startswith('#'))}


def said(got):
    count = collections.Counter(got.values())
    return ', '.join(f'{count[k]} {k}' for k in KINDS if count[k])


def save(name, got):
    os.makedirs(os.path.join(HERE, 'results'), exist_ok=True)
    fns, tests = split(got)
    with open(os.path.join(HERE, 'results', name + '.txt'), 'w') as f:
        f.write(f'# {said(fns)}\n')
        if tests: f.write(f'# {ALL}: {said(tests)}\n')
        got = dict(fns, **{k: v for k, v in tests.items() if v != 'right'})
        f.writelines(f'{v} {k}\n' for k, v in sorted(got.items()))


def split(got):
    """Those of the functions, and those of the tests with everything interpreted."""
    return {k: v for k, v in got.items() if not k.startswith(ALL)}, {k: v for k, v in got.items() if k.startswith(ALL)}


def measure(p, part, only, keep):
    project = Project(p)
    reach = project.reached()
    # Each name says by itself which machine takes it. Counting would depend on all before it, and if
    # one of them fails by itself on one machine only, some would run twice and others never.
    mine = lambda name: zlib.crc32(name.encode()) % part[1] == part[0] - 1
    keys = [k for k in sorted(reach) if (not only or only in k) and mine(k)]
    got, why, begin, twice = {}, {}, time.time(), []
    def try_twice(name, f):
        r = f()
        if r[0] != 'fails': return r
        # A test may fail now and then, or because the same program runs next to it: once more, alone.
        MINE.alone = True
        try: s = f()
        finally: MINE.alone = False
        if s[0] == 'fails': return s
        twice.append(f'`{name}`: {r[1][:200]}'.replace('\n', ' '))
        return s
    def one(k): return try_twice(k, lambda: project.alone(k, reach))
    def every(t): return try_twice(f'{ALL}: {t[0]} {t[1]}', lambda: project.at_once(*t))
    good = [t for t in sorted(project.good) if not only and mine(f'{t[0]} {t[1]}')]
    with futures.ThreadPoolExecutor(CORES) as pool:
        for n, (k, r) in enumerate(zip(keys, pool.map(one, keys))):
            got[k], why[k] = r[0], r[1].replace('\n', ' ')[:300]
            if n % 100 == 99: print(f'{p["name"]}: {n + 1} of {len(keys)}, {time.time() - begin:.0f} s', flush=True)
        for (x, t, _), r in zip(good, pool.map(every, good)):
            k = f'{ALL}: {x} {t}'; got[k], why[k] = r[0], r[1].replace('\n', ' ')[:3000]
    fns, tests = split(got)
    head = f'{p["name"]}' + (f' {part[0]}/{part[1]}' if part[1] > 1 else '')
    out = [f'### {head}', '', f'{said(fns)} ({time.time() - begin:.0f} s)', ''] + ([f'Its tests, {ALL}: {said(tests)}', ''] if tests else [])
    if twice: out += [f'Failed next to others, and not alone: {len(twice)}', ''] + [f'- {l}' for l in twice] + ['']
    # Why something started over. In the tests it is mostly the same few functions.
    reasons = collections.Counter(re.sub(r'^again: ', '', why[k]) for k, v in got.items() if v == 'again')
    if reasons: out += ['Started over:', ''] + [f'- {n} times {r[:250]}' for r, n in reasons.most_common(25)] + ['']
    was = expected(p['name'])
    worse, other = [], []
    for k, v in got.items():
        old = (was or {}).get(k)
        if v == 'fails' and old != 'fails': worse.append((k, old or 'new', v))
        # What started over and is refused now is not worse: it is known beforehand.
        elif old == 'right' and v == 'refused': worse.append((k, old, v))
        elif old and old != v and 'slow' not in (old, v): other.append((k, old, v))
    gone = [k for k in was or {} if k not in reach and not only and not k.startswith(ALL)]
    for title, l in (('Worse', worse), ('Changed', other)):
        if l: out += [f'**{title}**', ''] + [f'- `{k}`: was {old}, now {new}' + (f'. {why[k]}' if why[k] else '') for k, old, new in l] + ['']
    if gone and part[0] == 1: out += [f'No longer reached or not live any more: {len(gone)}, for instance `{gone[0]}`', '']
    if was is None: out += ['Nothing to compare with yet.', '']
    print('\n'.join(out), flush=True)
    if os.environ.get('GITHUB_STEP_SUMMARY'): open(os.environ['GITHUB_STEP_SUMMARY'], 'a').write('\n'.join(out) + '\n')
    os.makedirs(os.path.join(WORK, 'results'), exist_ok=True)
    json.dump(dict(name=p['name'], got=got, why=why), open(os.path.join(WORK, 'results', head.replace(' ', '-').replace('/', '-') + '.json'), 'w'), indent=0)
    if keep: save(p['name'], dict(was or {}, **got) if only or part[1] > 1 else got)
    return bool(worse)


def main():
    a, known = sys.argv[1:], projects()
    if not a or '--help' in a: return print(__doc__)
    if '--jobs' in a:
        return print(json.dumps([dict(name=p['name'], part=f'{i + 1}/{p["parts"]}') for p in known.values() for i in range(p['parts'])]))
    if '--collect' in a:
        all_ = collections.defaultdict(dict)
        for f in glob.glob(os.path.join(a[a.index('--collect') + 1], '**', '*.json'), recursive=True):
            j = json.load(open(f)); all_[j['name']].update(j['got'])
        for n, (what, kinds) in enumerate((('reached', KINDS), (f'tests, {ALL}', [k for k in KINDS if k != 'refused']))):
            total = collections.Counter()
            print(f'| project | {what} | ' + ' | '.join(kinds) + ' |\n|---|---|' + '---|' * len(kinds))
            for name in [n for n in known if n in all_]:
                count = collections.Counter(split(all_[name])[n].values()); total += count
                print(f'| {name} | {sum(count.values())} | ' + ' | '.join(str(count[k]) for k in kinds) + ' |')
            print(f'| **all** | {sum(total.values())} | ' + ' | '.join(str(total[k]) for k in kinds) + ' |\n')
        for name in all_: save(name, all_[name])
        return
    part, only, keep, names = (1, 1), None, False, []
    while a:
        x = a.pop(0)
        if x == '--part': part = tuple(int(n) for n in a.pop(0).split('/'))
        elif x == '--only': only = a.pop(0)
        elif x == '--save': keep = True
        elif x in known: names.append(x)
        else: sys.exit(f'{x}: not in projects/list.txt')
    if not os.path.exists(RUSTLIVE): sys.exit('first: cargo build --release')
    bad = [measure(known[n], part, only, keep) for n in names]
    if any(bad): sys.exit('worse than before')


if __name__ == '__main__':
    main()
