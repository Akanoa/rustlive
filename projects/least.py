#!/usr/bin/env python3
"""The smallest set of functions that have to be interpreted for a test to fail.

    projects/least.py PROGRAM TEST [SKIP,SKIP..]
    projects/least.py PROGRAM - [SKIP,SKIP..] ARGUMENT..

PROGRAM is what rustlive built, for instance the newest target/rustlive/target/debug/deps/ron-*.
It starts with everything that the test reaches, and leaves out more and more while it still fails.
With `-` as TEST the program itself has to fail, with these arguments."""
import os, subprocess, sys, tempfile


def main():
    if len(sys.argv) < 3: return print(__doc__)
    program, test = os.path.abspath(sys.argv[1]), sys.argv[2]
    never = set((sys.argv[3] if len(sys.argv) > 3 else '').split(',')) - {''}
    command = [program, *sys.argv[4:]] if test == '-' else [program, '--exact', test]
    trace = tempfile.mktemp()
    def run(**env):
        try: return subprocess.run(command, env=dict(os.environ, LIVE_QUIET='1', **env), capture_output=True, text=True, errors='replace', timeout=120)
        except subprocess.TimeoutExpired: return None
    run(LIVE_TRACE=trace)
    keys = sorted(set(open(trace).read().split('\n')) - {''} - never); os.remove(trace)
    def fails(on):
        r = run(LIVE='all', LIVE_SKIP=','.join(sorted(never | (set(keys) - set(on)))))
        return r is not None and r.returncode not in (0, 9)
    if not fails(keys): sys.exit(f'it does not fail with all {len(keys)} interpreted')
    on, parts = keys, 2
    while len(on) > 1:
        size = max(1, len(on) // parts)
        for i in range(0, len(on), size):
            rest = on[:i] + on[i + size:]
            if rest and fails(rest):
                on, parts = rest, max(parts - 1, 2)
                break
        else:
            if size == 1: break
            parts = min(len(on), parts * 2)
    print(f'{len(on)} of {len(keys)}:', *on, sep='\n  ')
    r = run(LIVE='all', LIVE_SKIP=','.join(sorted(never | (set(keys) - set(on)))))
    print((r.stdout + r.stderr)[-1500:])


if __name__ == '__main__':
    main()
