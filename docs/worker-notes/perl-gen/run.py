import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from ex import EX

SKIP = {'print', 'join', 'map', 'defined', 'ref', 'q', 'sub', 'eval', 'new', 'my'}


def program(body):
    imp = sorted(set(re.findall(r'(?<![:\w>$@%])([a-z_][a-z0-9_]*)\s*\(', body)) - SKIP)
    use_line = "use Math::RiceMath::FiniteFieldsCodes qw(%s);" % ' '.join(imp) if imp else "use Math::RiceMath::FiniteFieldsCodes ();"
    return "use strict;\nuse warnings;\n%s\n\n%s\n" % (use_line, body)


def run(prog):
    r = subprocess.run(['perl', '-Iperl/lib', '-e', prog], capture_output=True, text=True)
    return r.stdout, r.stderr


if __name__ == '__main__':
    for n, (c, b) in EX.items():
        o, er = run(program(b))
        print(n, '=>', repr(o) if not er else 'ERR ' + er[:200])
