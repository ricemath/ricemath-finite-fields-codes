"""Build docs/perl.md. Run from the repository root: python3 -I docs/worker-notes/perl-gen/build.py"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, 'tools')
from ex import EX
from run import program, run
import check_pages as cp

ref_text = Path('docs/pages/functions.md').read_text()
old = Path('docs/perl.md').read_text()
example_pl = Path('perl/examples/example.pl').read_text()

# --- reference sections
REF = {}
for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", ref_text, re.S | re.M):
    f = {}
    for key in ('In plain words', 'Inputs', 'Result', 'It fails when', 'Method'):
        mm = re.search(r"\*\*" + key + r":\*\*\s*(.+)", m.group(2))
        f[key] = mm.group(1).strip() if mm else ''
    REF[m.group(1)] = f
plain_lib = re.search(r"## In plain words\n\n(.+?)\n", ref_text).group(1)

# Perl header name for each reference name
def perl_name(r):
    if r.startswith('Fp::') or r.startswith('ExtField::'):
        return r.replace('::', '->')
    return r

PERL_ONLY = {
    'count_irreducible': ('Counts the monic irreducible polynomials of a given degree over the field.',
        'A field; `m`, the degree, from 1 to 64.',
        'The exact count. It is a decimal number.',
        '`m` is outside 1 to 64 (InvalidInput), or the count does not fit 128 bits (Overflow).',
        'It sums the Moebius function over the divisors of `m` with the powers of `p`.'),
    'count_primitive': ('Counts the primitive polynomials of a given degree over the field.',
        'A field; `m`, the degree, from 1 to 64, with `p^m - 1` below 2^64.',
        'The exact count. It is a decimal number.',
        '`m` is outside its range (InvalidInput), or `p^m - 1` does not fit 64 bits (Overflow).',
        'It uses the Euler totient of `p^m - 1`, divided by `m`.'),  # names that exist only in Perl: plain words, inputs, result, fails, method
    'rs_decode_erasures': ('Repairs a Reed-Solomon word when you know which places are damaged. A known damaged place costs less than an unknown one.',
        'A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `erasures`, a list of distinct damaged places counted from 0; `out`, a list of `n` places.',
        'The number of repaired symbols. The repaired word is in `out`.',
        'The code is not valid, an erasure place is repeated or out of range, 2 times the unknown errors plus the erasures is above `n - k`, or `out` is too short.',
        'It finds the error values from the syndromes with a locator that has the erasure places built in.'),
    'rm1_decode_ml': ('Repairs a first-order Reed-Muller word by trying all codewords and keeping the nearest one.',
        '`m`, from 1 to 6; `word`, a number below `2^(2^m)`.',
        'The message, the repaired codeword and the number of repaired bits.',
        '`m` is outside 1 to 6 or the word is too large.',
        'It uses a fast transform to find the codeword with the most agreements. A tie gives the least codeword.'),
    'rm1_decode_soft': ('Repairs a first-order Reed-Muller word from soft values. A soft value says how sure the receiver is about each bit.',
        '`m`, from 1 to 6; `soft`, a list of `2^m` whole numbers whose absolute value is at most `2^20`. A positive value favours bit 0 and a negative value favours bit 1.',
        'The message, the repaired codeword and the number of bits that differ from the hard decisions.',
        '`m` is outside 1 to 6, the list has a wrong length or a value is too large.',
        'It uses a fast transform on the soft values and keeps the codeword with the highest score.'),
    'qr_generators': ('Gives the two generator polynomials of the binary quadratic-residue code of a prime length.',
        '`n`, a prime from 7 to 63 with `n` mod 8 equal to 1 or 7.',
        'A list of two packed generators, in ascending order.',
        '`n` is not valid (InvalidInput), or the generators are not found (NoValue).',
        'It builds the generators from the quadratic residues modulo `n`.'),
    'cyclic_encode': ('Encodes a message with a binary cyclic code that you describe by its generator polynomial.',
        '`n`, from 2 to 63; `g`, a packed generator that is not constant, has a degree below `n` and divides `x^n + 1`; `message`, a number below `2^(n - degree of g)`.',
        'A codeword of `n` bits.',
        '`n` or `g` is not valid, or the message is too large.',
        'It multiplies the message by `g` and puts the check bits in the low places.'),
}
for k, v in PERL_ONLY.items():
    REF[k] = dict(zip(('In plain words', 'Inputs', 'Result', 'It fails when', 'Method'), v))

NOT_IN = ['Fp::reduce', 'Fp::add', 'Fp::sub', 'Fp::neg', 'Fp::mul', 'Fp::pow', 'Fp::inv', 'Fp::div', 'Fp::order', 'Fp::primitive_root']
for n in ('order_of_x',):
    pass
have_ref = set(REF)
# functions in the reference that Perl lacks
for r in REF:
    if r not in EX and r not in NOT_IN:
        print('MISSING EXAMPLE', r, file=sys.stderr)

BIG = {'sphere_volume', 'singleton_bound', 'hamming_bound', 'gilbert_varshamov_bound', 'plotkin_bound',
       'griesmer_length', 'krawtchouk', 'ExtField::order', 'count_irreducible', 'count_primitive'}
TYPES = {
    'field': ('`Fp` object', 'none', 'The prime field.'),
    'ext': ('`ExtField` object', 'none', 'The extension field.'),
    'out': ('array reference', 'field numbers', ''),
    'quotient': ('array reference', 'field numbers', ''),
    'remainder': ('array reference', 'field numbers', ''),
    'rows': ('array reference', 'packed binary rows', ''),
    'p': ('integer', 'none', ''),
}
POLY = {'a', 'b', 'f', 'm', 'modulus', 'generator', 'message', 'word', 'soft', 'erasures'}


def params(call):
    inner = re.search(r"\((.*)\)`", call)
    inner = inner.group(1) if inner else ''
    names = re.findall(r"\\?[@$](\w+)", inner)
    if call.startswith('`$field->') or call.startswith('`$ext->'):
        names = ['ext' if '$ext' in call else 'field'] + names
    return names


def pick_piece(inputs, name):
    for piece in re.split(r";\s*|\.\s+", inputs):
        if re.search(r"`" + re.escape(name) + r"`", piece):
            piece = piece.strip().rstrip('.')
            return piece
    return ''


def type_of(fn, name, call):
    if name in ('field', 'ext'):
        return TYPES[name][0]
    if name in ('out', 'quotient', 'remainder', 'rows'):
        return 'array reference of integers'
    if name in ('a', 'b', 'f', 'modulus', 'generator', 'soft', 'erasures') or (name == 'm' and 'mod' in fn) or (name in ('message', 'word') and ('rs_' in fn or 'rs_decode' in fn)):
        if fn.startswith('ExtField') and name in ('a', 'b'):
            return 'array reference of integers'
        return 'array reference of integers'
    if name in ('g', 'prim') or name in ('message', 'word'):
        return 'integer (packed bits)' if name != 'message' or 'rs' not in fn else 'array reference'
    return 'integer'


def unit_of(fn, name):
    if name in ('field', 'ext'):
        return 'none'
    if name in ('out', 'quotient', 'remainder'):
        return 'field numbers (below p)' if not fn.startswith(('bch', 'rm_gen')) else 'integers'
    if name in ('a', 'b', 'f', 'modulus', 'generator', 'm') and (fn.startswith(('poly', 'Ext', 'is_', 'order', 'first', 'squarefree', 'distinct', 'equal', 'factor', 'weight', 'rs_'))) and name != 'm':
        return 'coefficients, lowest power first' if name != 'generator' else 'field symbols, row by row'
    if name in ('message', 'word', 'g', 'prim'):
        return 'bits (bit i is coordinate i)' if not fn.startswith('rs') else 'field symbols'
    if name in ('n', 'k', 'm', 'r', 't', 'd', 'j', 'x', 'q', 'e', 'c', 'alpha', 'p'):
        return 'none (a count)' if name not in ('alpha', 'c', 'x', 'p') else 'none (a field number)'
    return 'none'


def limits(piece):
    ls = re.findall(r"(?:from \S+ to \S+(?: - 1)?|below `?\w+`?(?: - 1)?|at least \d+|at most [^,;.]+|not zero|non-zero|a prime)", piece)
    return '; '.join(dict.fromkeys(ls)) if ls else 'see the meaning'


def meaning(piece, name):
    s = piece
    s = re.sub(r"^`[^`]+`(?:,? and `[^`]+`)?,?\s*", '', s)
    s = s.strip()
    if not s:
        return TYPES.get(name, ('', '', ''))[2] or 'The ' + name + ' argument.'
    return s[0].upper() + s[1:]


def kinds(fails):
    ks = []
    low = fails.lower()
    if 'does not fail' in low:
        return []
    if 'too short' in low:
        ks.append(('BufferTooSmall', 'An output list is too short. Make it longer.'))
    if 'decoding failure' in low or 'too many wrong' in low or 'more than `t` wrong' in low:
        ks.append(('DecodingFailure', 'The word has more damage than the code can repair. Ask for the word again.'))
    if 'too large for' in low or 'result is too large' in low or 'too many codewords' in low:
        ks.append(('Overflow', 'The exact result does not fit the checked size. Use smaller inputs.'))
    if 'zero' in low and ('inverse' in low or 'is zero' in low) and 'monic' not in low:
        ks.append(('NoInverse', 'The value has no inverse. Do not use zero.'))
    if 'no order' in low or 'bound does not hold' in low:
        ks.append(('NoValue', 'No answer exists for these values. Change the inputs.'))
    ks.append(('InvalidInput', 'An input is outside its range. Read the name and the reason in the error, and correct that input.'))
    return ks


def result_text(fn, r):
    res = r['Result']
    if fn == 'Fp::new':
        return '`Fp` object, the field for arithmetic modulo `p`.'
    if fn == 'ExtField::new':
        return '`ExtField` object, the extension field.'
    if 'The message, the repaired codeword' in res:
        return ('`BinaryDecoded` object. Its fields are:\n'
                '  - `codeword()`: the repaired codeword, an integer of bits.\n'
                '  - `message()`: the message, an integer of bits.\n'
                '  - `errors()`: the number of changed bits, an integer.')
    if fn in ('poly::div_rem',):
        return 'A list of two integers: the length of the quotient and the length of the remainder. Each length counts coefficients; the zero polynomial has length 0.'
    if fn in ('squarefree_factorization', 'distinct_degree_factorization', 'equal_degree_factorization', 'factor'):
        return ('Integer: the number of entries written to `@out`. Each entry is a hash reference with two fields: '
                '`poly` (array reference of coefficients, lowest power first) and `multiplicity` (integer). '
                + ('For this call, `multiplicity` is the degree of the factors in the group. ' if fn.startswith('distinct') else '')
                + 'Give `@out` 64 hash references.')
    if fn == 'poly::degree':
        return 'Integer, the highest power with a non-zero coefficient, or `undef` for the zero polynomial.'
    if res.startswith('True'):
        return 'Integer, 1 for true and 0 for false.'
    if fn in BIG or fn == 'ExtField::order':
        return '`Math::BigInt` object. ' + res
    if fn in ('ExtField::add', 'ExtField::sub', 'ExtField::mul', 'ExtField::inv', 'ExtField::pow', 'ExtField::frobenius'):
        return res + ' The call returns `undef`.'
    if fn.startswith(('rs_generator',)):
        return 'Integer, the length of the generator, written to `@out` as coefficients. ' + 'The generator has `n - k + 1` coefficients.'
    if fn in ('rs_encode', 'rs_syndromes', 'bch_syndromes', 'weight_distribution', 'macwilliams'):
        return res + ' The call returns `undef`.'
    if fn == 'rm_generator':
        return 'Integer, the number of rows `k`. The rows are written to `@rows` as integers of `2^m` bits.'
    if fn == 'qr_generators':
        return 'A list of two integers (packed generators), the smaller first.'
    if fn in ('ExtField::trace', 'ExtField::norm', 'poly::eval', 'Fp::modulus'):
        return 'Integer. ' + res
    return 'Integer. ' + res


def slug(h):
    s = h.lower().replace('`', '')
    s = re.sub(r"[^a-z0-9_ -]", '', s)
    return s.replace(' ', '-')


order = list(EX)
# keep reference order, then Perl-only functions
ref_order = [perl_for for perl_for in REF if perl_for in EX]
extras = [k for k in EX if k not in REF]
ORDER = ref_order + extras

GROUPS = [
    ('Prime fields', ['Fp::new', 'Fp::modulus', 'is_prime']),
    ('Polynomials over a prime field', [f for f in ORDER if f.startswith('poly::')]),
    ('Extension fields', [f for f in ORDER if f.startswith('ExtField::')]),
    ('Irreducible and primitive polynomials', ['is_irreducible', 'order_of_x', 'is_primitive', 'first_irreducible', 'first_primitive', 'count_irreducible', 'count_primitive']),
    ('Factoring', ['squarefree_factorization', 'distinct_degree_factorization', 'equal_degree_factorization', 'factor']),
    ('Hamming codes', [f for f in ORDER if 'hamming' in f and 'bound' not in f]),
    ('BCH codes', [f for f in ORDER if f.startswith('bch') or f in ('qr_generators', 'cyclic_encode')]),
    ('Reed-Solomon codes', [f for f in ORDER if f.startswith('rs_')]),
    ('Reed-Muller codes', [f for f in ORDER if f.startswith('rm')]),
    ('Bounds', ['sphere_volume', 'singleton_bound', 'hamming_bound', 'gilbert_varshamov_bound', 'plotkin_bound', 'griesmer_length']),
    ('Weights', ['weight_distribution', 'krawtchouk', 'macwilliams']),
]
used = [f for _, fs in GROUPS for f in fs]
assert sorted(used) == sorted(ORDER), (set(ORDER) ^ set(used))

blocks = []
index_rows = []
for gname, fns in GROUPS:
    blocks.append('### ' + gname + '\n')  # placeholder removed below
blocks = []
for gname, fns in GROUPS:
    blocks.append('')
    for fn in fns:
        r = REF[fn]
        call, body = EX[fn]
        hname = perl_name(fn)
        head = '`%s`' % hname
        ps = params(call)
        rows = []
        for p in ps:
            piece = pick_piece(r['Inputs'], p)
            if not piece and p in ('field', 'ext'):
                piece = 'A field'
            rows.append('| `%s` | %s | %s | %s | %s |' % (p, type_of(fn, p, call), unit_of(fn, p), meaning(piece, p), limits(piece)))
        if not rows:
            rows = ['| (none) | | | | |']
        prog = program(body)
        out, err = run(prog)
        assert not err, (fn, err)
        ks = kinds(r['It fails when'])
        if ks:
            errs = '\n'.join('  - `%s`: %s' % k for k in ks[:-1]) + ('\n' if len(ks) > 1 else '') + '  - `InvalidInput`: ' + ks[-1][1] + ' ' + 'Cause: ' + r['It fails when']
            errs = errs.replace('\n', '\n')
        else:
            errs = '  - None. This function does not throw an error for valid values.'
        sec = '\n'.join([
            '### ' + head, '',
            '- **In plain words:** ' + r['In plain words'], '',
            '- **Call:** ' + call, '',
            '- **Inputs:**', '', '  | Name | Type | Unit | Meaning | Limits |', '  |---|---|---|---|---|',
            *['  ' + x for x in rows], '',
            '- **Result:** ' + result_text(fn, r), '',
            '- **Errors:**', errs, '',
            '- **Example:**', '',
            '```perl', prog.rstrip('\n'), '```', '',
            '```text', out.rstrip('\n'), '```', '',
            '- **Method:** ' + r['Method'], '',
        ])
        blocks.append(sec)
        index_rows.append('| %s | [`%s`](#%s) | %s |' % (gname, hname, slug(head), call.strip('`').split('(')[0].replace('Math::RiceMath::FiniteFieldsCodes::', '')))
        # one line of the old table text
index = '| Group | Function | Perl name |\n|---|---|---|\n' + '\n'.join(index_rows)
not_in = 'Not in this language: ' + ', '.join('`%s`' % n.replace('::', '->') for n in NOT_IN) + '.'
body = '\n'.join(blocks)

page = f"""# Math::RiceMath::FiniteFieldsCodes, for Perl

{cp.LANGUAGES_LINE}

{plain_lib}

The Perl module `Math::RiceMath::FiniteFieldsCodes` is a pure-Perl version of the library. It needs no compiler and no module outside the Perl core.

## Install

The module is in this repository. It is in no package registry, so you build it from a checkout.

- **Supported versions:** Perl 5.20 or newer.
- **Platforms:** any platform that runs Perl 5.20. The code is pure Perl.
- **Needed modules:** only core modules (`Math::BigInt` keeps large numbers exact). The test suite also needs `Test2::V0`.

To run a program with no install, give Perl the library folder from the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
```

To install the module, use the standard commands:

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Use `perl Makefile.PL INSTALL_BASE=/chosen/path` for a private install. Then add its `lib/perl5` folder to `PERL5LIB`.

Import only the functions that you use:

```perl
use Math::RiceMath::FiniteFieldsCodes qw(is_prime hamming_encode);
```

All functions are also in their own module, for example `Math::RiceMath::FiniteFieldsCodes::Poly::sub`. Use the full name for the two polynomial functions `sub` and `eval`, so that Perl does not read them as keywords.

## Quick start

This program gets results and catches an error. It is the file `perl/examples/example.pl`.

```perl
{example_pl.rstrip()}
```

<!-- expected output of perl/examples/example.pl -->

```text
{{EXAMPLE_OUT}}
```

This second program shows an error by itself. An error is an object, so you test it with `ref` and `isa`.

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_encode);

my $ok = eval {{ hamming_encode( 9, 1 ); 1 }};
my $error = $@;
if ( !$ok && ref $error ) {{
    print $error->kind, ': ', $error->name, "\\n";
}}
```

```text
{{ERROR_OUT}}
```

## Functions

Each function has its own section below. The table is an index: click a name to go to its section.

{index}

Every function takes plain Perl values. A polynomial is an array reference of coefficients, lowest power first. Each coefficient is below the prime `p`. A polynomial has at most 65 coefficients (degree 64). A packed binary word is an integer: coordinate `i` is bit `i`. An output list (`@out`) must have enough entries before the call. The call clears the entries after the answer. Do not use one list as both input and output.

{not_in}

{body}
## Errors

A call throws an object. The object class derives from `Math::RiceMath::FiniteFieldsCodes::Error`. The classes are:

- `InvalidInput`: an input is outside its range. `name()` gives the argument and `reason()` gives the cause.
- `BufferTooSmall`: an output list is too short. `name()` gives the list and `needed()` gives the entries that it needs.
- `NoInverse`: a value has no inverse.
- `NoValue`: no answer exists for these values. `reason()` gives the cause.
- `Overflow`: the exact result does not fit the checked size. `reason()` gives the cause.
- `DecodingFailure`: a word has more damage than the code can repair.

Every error has `kind()`, the class name, and `message()`, the text. An error object turns into its message text when you print it.

To catch an error, run the call in `eval`. Save `$@` at once. Test it with `ref` and `isa`. Do not read the message text to find the kind. Do not use an output list after a failed call.

```perl
my $ok = eval {{ Math::RiceMath::FiniteFieldsCodes::Fp->new(4); 1 }};
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput') ) {{
    print 'bad argument: ', $error->name, "\\n";
}}
```

## Number types

- **Small integers:** plain Perl integers. Use them for counts, lengths, field numbers and packed words.
- **Large exact numbers:** the bound functions, `krawtchouk`, `sphere_volume` and `ExtField->order` return `Math::BigInt` objects. They keep the full exact value. Do not turn them into floating-point numbers.
- **Exponents and counts above the Perl integer range:** pass a decimal string. The function reads the string as an exact whole number.
- **True and false:** 1 and 0.
- **Polynomials and symbol lists:** array references of integers.
- **`Fp` object:** a checked prime field. `Fp->new($p)` needs a prime `p` below 2^32. `modulus()` gives `p`.
- **`ExtField` object:** the quotient algebra of polynomials modulo a monic polynomial of degree 1 to 32. An element has exactly `m` coefficients, each below `p`. If you give a modulus that you can split, the object is not a field and some elements have no inverse.
- **`BinaryDecoded` object:** the result of a binary decoder. The methods `codeword()`, `message()` and `errors()` give the repaired word, the message and the number of changed bits.
- **Factor entries:** hash references `{{ poly => [...], multiplicity => $count }}`.
- **Limits:** `Math::RiceMath::FiniteFieldsCodes::Types::MAX_DEGREE()` is 64 and `MAX_LEN()` is 65.

A decoder gives back a nearby codeword. When the damage is beyond the correction radius, the decoder can fail, or it can give another codeword.

## Accuracy

All results are exact whole numbers. The module uses no floating-point number, no rounding and no tolerance.

The tests in `perl/t/` compare each result with a stored list of expected answers. The expected answers come from the checks that the Rust library also passes. A test compares the text of each result for equality. The largest error is 0 on every case that was compared. These cases show agreement on the cases tried. They are not a proof for all inputs.

## Release notes

Newest first. These notes show only what a Perl user can see. The [full change log](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md) has the other languages.

### Unreleased

Nothing yet.

### 0.1.1 (2026-12-08)

- The module version is 0.1.1. The module is in this repository and in no package registry.

### 0.1.0 (2026-12-08)

- First release of the library: exact finite-field and coding-theory functions that use whole numbers only.
- Field functions: prime fields and extension fields.
- Polynomial functions: add, multiply, divide with remainder, greatest common divisor, evaluate and derivative.
- Factoring: square-free, distinct-degree, equal-degree and full factoring.
- Irreducible and primitive polynomials: tests and search.
- Codes: Hamming, extended Hamming, BCH, Reed-Solomon and Reed-Muller, with encode and decode functions.
- Bounds and weights: sphere volume, Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds, weight distribution, Krawtchouk polynomials and the MacWilliams transform.

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

These notes are for people who work on the Perl code.

- The Perl module is a pure-Perl port. It uses no compiler, no Rust library and no C binding.
- The module does not give the field arithmetic methods of the Rust `Fp` type. `Fp` has a checked prime and its reader.
- Polynomial searches use height first, then lower-coefficient integer order. Order and primitive calculations need `p^degree - 1` to fit in 64 bits.
- Reed-Solomon needs `n` from 2 to 64, `k` from 1 to `n - 1`, `alpha` of order `n`, a message of `k` symbols and a word of `n` symbols, all below `p`. The error-only decoder repairs up to `floor((n - k) / 2)` errors.
- BCH needs `m` from 2 to 6, a primitive binary `prim` of degree `m`, `t` at least 1, a generator degree below `n = 2^m - 1` and words that fit `n` bits. Hamming parity is at the power-of-two places. BCH and cyclic encoders put parity in the low bits. Reed-Solomon words hold the parity symbols before the message.
- The three q-ary size bounds need `q` at least 2, `n` at least 1 and `d` from 1 to `n`. Their results fit 128 bits.
- Square-free groups use `multiplicity` as the repeat count. Distinct-degree groups use it as the degree of the factors. Full and equal-degree factors are sorted by degree, then by lower-coefficient integer order. These hashes differ from the stand-alone `Factor` value class, which has `multiplicity()`, `len()`, `coeffs()` and `poly()`.
- `ExtField` accepts a modulus that you can split, so it can stand for a quotient algebra with zero divisors.
- The helper classes are loaded by the main module and are not exported. `Error` and its subclasses have `new` and `throw` with named fields.

### Lint and tests

From the repository root, `bash tools/gate.sh` runs a syntax check with `perl -Iperl/lib -c`, `podchecker -warnings -warnings`, the lint exception format check, `perlcritic --profile perl/.perlcriticrc perl` and a `perltidy` comparison with `perl/.perltidyrc` (the last two when installed). A needed lint exception uses `## no critic (Policy::Name) -- reason` on the smallest scope. The gate runs `prove -I perl/lib -r perl/t` when `Test2::V0` is installed. A good gate run ends with `GATE GREEN`.

`perl/t/20-docs.t` checks that every exported name is on this page and that the Quick start program equals `perl/examples/example.pl`. It also runs every Perl example block of this page and compares its printed output with the text block after it. `perl/t/21-dist.t` copies the manifest files to a temporary folder outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks the tarball. It skips with a reason when `make` is missing. Neither packaging command publishes anything.

{cp.FOOTER}
"""
# real outputs for the quick-start blocks
o1, e1 = run(example_pl)
assert not e1, e1
sec_prog = re.search(r"This second program.*?```perl\n(.*?)```", page, re.S).group(1)
o2, e2 = run(sec_prog)
assert not e2, e2
page = page.replace('{EXAMPLE_OUT}', o1.rstrip('\n')).replace('{ERROR_OUT}', o2.rstrip('\n'))
Path('docs/perl.md').write_text(page)
print('written', len(page))
