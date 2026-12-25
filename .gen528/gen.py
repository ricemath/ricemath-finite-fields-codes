# Makes the Go documentation page (docs/pages/functions.md rendered for Go) from
# .gen528/head.md, .gen528/tail.md and the example programs in EX below.
# Guarded by tests/gen528_refactor.rs (lint, sample digest, one example per function).
"""Render the Go reference and examples from the shared function documentation."""

import asyncio
import importlib
import io
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = str(Path.cwd())
G = Path(ROOT) / ".gen528"
ref_text = Path("docs/pages/functions.md").read_text(encoding="utf-8")
secs = {}
for m in re.finditer(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", ref_text, re.DOTALL | re.MULTILINE):
    secs[m.group(1).strip().strip("`")] = m.group(2)


def camel(s: str) -> str:
    """Convert an underscore-separated name to a Go name."""
    return "".join(x.capitalize() for x in s.split("_"))


gosrc = ""
for fn in sorted(Path("go").iterdir()):
    if fn.name.endswith(".go") and not fn.name.endswith("_test.go"):
        gosrc += fn.read_text(encoding="utf-8") + "\n"


def signature(recv: str | None, name: str) -> tuple[str, str, str, str | None] | None:
    """Find a Go function or method signature in the source text."""
    if recv:
        m = re.search(
            r"^func \((\w+) " + recv + r"\) " + name + r"\((.*?)\)\s*(.*?)\s*\{",
            gosrc,
            re.MULTILINE,
        )
        if not m:
            return None
        return (
            (f"func ({m.group(1)} {recv}) {name}({m.group(2)}) {m.group(3)}").strip(),
            m.group(2),
            m.group(3),
            m.group(1),
        )
    m = re.search(r"^func " + name + r"\((.*?)\)\s*(.*?)\s*\{", gosrc, re.MULTILINE)
    if not m:
        return None
    return (
        (f"func {name}({m.group(1)}) {m.group(2)}").strip(),
        m.group(1),
        m.group(2),
        None,
    )


def gomap(key: str) -> tuple[str, str | None, str]:
    """Map a reference key to its Go heading, receiver and name."""
    if "::" in key:
        g, n = key.split("::")
        if g == "poly":
            return "poly." + camel(n), None, camel(n)
        if n == "new":
            return g + ".New", None, "New" + g
        return g + "." + camel(n), g, camel(n)
    if key == "factor":
        return "factor", None, "NewFactor"
    return key, None, camel(key)


EXTRA = {
    "rs_decode_erasures": ("Repairs a Reed-Solomon word when you also know which places are "
                           "lost. A lost place is easier to repair than an unknown error, so the "
                           "code repairs more damage."),
    "rm1_decode_ml": ("Repairs a damaged first-order Reed-Muller word by finding the nearest "
                      "codeword. It is the best decoder for this code."),
    "rm1_decode_soft": ("Repairs a first-order Reed-Muller word from soft values. A soft value "
                        "is a signed number for each bit: its sign is the guess for the bit, and "
                        "its size tells how sure the guess is."),
    "count_irreducible": ("Counts the irreducible monic polynomials of a given degree over a "
                          "prime field."),
    "count_primitive": "Counts the primitive polynomials of a given degree over a prime field.",
    "qr_generators": ("Gives the two generator polynomials of the binary quadratic-residue code "
                      "for a prime length."),
    "cyclic_encode": ("Encodes a message with a binary cyclic code that you give by its "
                      "generator polynomial."),
}
XD = {
    "rs_decode_erasures": (
        ("A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `erasures`, the places "
         "that are lost; `out`, a list of `n` places."),
        "The number of symbols that the decoder changed. The corrected codeword is in `out`.",
        ("An input is not valid, a place in `erasures` is repeated or out of range, there are "
         "too many erasures, `out` is too short, or there is too much damage (a decoding "
         "failure)."),
        ("Berlekamp-Massey with a locator that starts from the erasures, then a Chien search "
         "and the Forney formula."),
    ),
    "rm1_decode_ml": (
        "`m`, from 1 to 6; `word`, a number with `2^m` bits.",
        ("A `BinaryDecoded` value: the nearest codeword, its message and the number of wrong "
         "bits."),
        "`m` is outside its range, or `word` has too many bits.",
        "It turns the bits into soft values and calls the soft decoder.",
    ),
    "rm1_decode_soft": (
        ("`m`, from 1 to 6; `soft`, a list of `2^m` signed numbers, each from -1048576 to "
         "1048576."),
        ("A `BinaryDecoded` value: the best codeword, its message and the number of bits that "
         "differ from the signs of `soft`."),
        "`m` is outside its range, `soft` has the wrong length, or a value is too large.",
        ("It finds the codeword with the largest sum of `soft[j]` times (-1) to the power of "
         "the codeword bit."),
    ),
    "count_irreducible": (
        "A field; `m`, the degree, from 1 to 64.",
        "The count, as a `*big.Int`.",
        "`m` is outside 1 to 64, or an input is not valid.",
        ("It sums the Moebius function times a power of `p` over the divisors of `m`, and "
         "divides by `m`."),
    ),
    "count_primitive": (
        "A field; `m`, the degree, from 1 to 64.",
        "The count, as a `uint64`.",
        "`m` is outside 1 to 64, or the count is too large for 64 bits.",
        "It divides Euler's totient of `p^m - 1` by `m`.",
    ),
    "qr_generators": (
        "`n`, a prime from 7 to 63 that leaves 1 or 7 when you divide it by 8.",
        ("Two `uint64` numbers: the two generator polynomials of degree `(n-1)/2`, written as "
         "bits, the smaller first."),
        "`n` is not valid, or the two generators do not exist.",
        ("It takes the greatest common divisor of `x^n + 1` and the polynomials of the "
         "residues and of the non-residues."),
    ),
    "cyclic_encode": (
        ("`n`, the length, from 2 to 63; `g`, the generator polynomial, written as bits; "
         "`message`, a number below `2^k`, where `k` is `n` minus the degree of `g`."),
        "The codeword as a `uint64`.",
        "`n` is outside its range, `g` is not valid, or the message is too large.",
        ("It shifts the message up by the degree of `g` and adds the remainder after division "
         "by `g`."),
    ),
}
F7 = "f, _ := fc.NewFp(7)\n"
F2 = "f, _ := fc.NewFp(2)\n"
F3 = "f, _ := fc.NewFp(3)\n"
EXT = F2 + "e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})\n"
EO = EXT + "out := make([]uint32, 3)\n"
PO = "out := make([]uint32, fc.MaxLen)\n"


def pl(call: str, args: str) -> str:
    """Build a polynomial example with a caller-owned output buffer."""
    return F7 + PO + f"n, err := fc.{call}(f, {args}, out)\nfmt.Println(out[:n], err)"


def facs(setup: str, call: str) -> str:
    """Build an example that prints each polynomial factor."""
    return (
        setup
        + f"out := make([]fc.Factor, 8)\nn, err := {call}\n"
        + "for _, x := range out[:n] {\n\tfmt.Println(x.Poly(), x.Multiplicity)\n"
        + "}\nfmt.Println(err)"
    )


def dec(call: str) -> str:
    """Append decoded-word output to an example."""
    return call + '\nfmt.Printf("%+v %v\\n", d, err)'


EX = {
    "Fp::new": "f, err := fc.NewFp(7)\nfmt.Println(f.Modulus(), err)",
    "Fp::modulus": F7 + "fmt.Println(f.Modulus())",
    "Fp::reduce": F7 + "fmt.Println(f.Reduce(100))",
    "Fp::add": F7 + "fmt.Println(f.Add(5, 4))",
    "Fp::sub": F7 + "fmt.Println(f.Sub(2, 5))",
    "Fp::neg": F7 + "fmt.Println(f.Neg(3))",
    "Fp::mul": F7 + "fmt.Println(f.Mul(4, 5))",
    "Fp::pow": F7 + "fmt.Println(f.Pow(3, 5))",
    "Fp::inv": F7 + "v, err := f.Inv(3)\nfmt.Println(v, err)",
    "Fp::div": F7 + "v, err := f.Div(1, 3)\nfmt.Println(v, err)",
    "Fp::order": F7 + "v, err := f.Order(2)\nfmt.Println(v, err)",
    "Fp::primitive_root": F7 + "fmt.Println(f.PrimitiveRoot())",
    "is_prime": "fmt.Println(fc.IsPrime(97), fc.IsPrime(91))",
    "poly::degree": "fmt.Println(fc.Degree([]uint32{1, 2, 3}), fc.Degree([]uint32{0, 0}))",
    "poly::add": pl("Add", "[]uint32{1, 2, 3}, []uint32{6, 5}"),
    "poly::sub": pl("Sub", "[]uint32{1, 2, 3}, []uint32{6, 5}"),
    "poly::scale": pl("Scale", "[]uint32{1, 2, 3}, 4"),
    "poly::mul": pl("Mul", "[]uint32{1, 1}, []uint32{1, 1}"),
    "poly::div_rem": F7
    + (
        "q := make([]uint32, fc.MaxLen)\nr := make([]uint32, "
        "fc.MaxLen)\nqn, rn, err := fc.DivRem(f, []uint32{1, 0, 1}, "
        "[]uint32{1, 1}, q, r)\nfmt.Println(q[:qn], r[:rn], err)"
    ),
    "poly::rem": pl("Rem", "[]uint32{1, 0, 1}, []uint32{1, 1}"),
    "poly::monic": pl("Monic", "[]uint32{2, 4}"),
    "poly::gcd": pl("Gcd", "[]uint32{6, 0, 1}, []uint32{1, 1}"),
    "poly::eval": F7 + "v, err := fc.Eval(f, []uint32{1, 2, 3}, 2)\nfmt.Println(v, err)",
    "poly::derivative": pl("Derivative", "[]uint32{1, 2, 3}"),
    "poly::mul_mod": pl("MulMod", "[]uint32{1, 1}, []uint32{1, 1}, []uint32{1, 0, 1}"),
    "poly::pow_mod": pl("PowMod", "[]uint32{1, 1}, 5, []uint32{1, 0, 1}"),
    "ExtField::new": F2
    + ("e, err := fc.NewExtField(f, []uint32{1, 1, 0, 1})\nfmt.Println(e.Degree(), err)"),
    "ExtField::add": EO
    + ("err := e.Add([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)\nfmt.Println(out, err)"),
    "ExtField::sub": EO
    + ("err := e.Sub([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)\nfmt.Println(out, err)"),
    "ExtField::mul": EO
    + ("err := e.Mul([]uint32{0, 1, 0}, []uint32{0, 0, 1}, out)\nfmt.Println(out, err)"),
    "ExtField::inv": EO + "err := e.Inv([]uint32{0, 1, 0}, out)\nfmt.Println(out, err)",
    "ExtField::pow": EO + "err := e.Pow([]uint32{0, 1, 0}, 5, out)\nfmt.Println(out, err)",
    "ExtField::frobenius": EO + "err := e.Frobenius([]uint32{0, 1, 0}, out)\nfmt.Println(out, err)",
    "ExtField::trace": EXT + "v, err := e.Trace([]uint32{0, 1, 0})\nfmt.Println(v, err)",
    "ExtField::norm": EXT + "v, err := e.Norm([]uint32{0, 1, 0})\nfmt.Println(v, err)",
    "ExtField::min_poly": EXT
    + (
        "mp := make([]uint32, 4)\nn, err := e.MinPoly([]uint32{0, 1, 0}, "
        "mp)\nfmt.Println(mp[:n], err)"
    ),
    "ExtField::order": EXT + "v, err := e.Order([]uint32{0, 1, 0})\nfmt.Println(v, err)",
    "is_irreducible": F2
    + "v, err := fc.IsIrreducible(f, []uint32{1, 1, 0, 1})\nfmt.Println(v, err)",
    "order_of_x": F2 + "v, err := fc.OrderOfX(f, []uint32{1, 1, 0, 1})\nfmt.Println(v, err)",
    "is_primitive": F2 + "v, err := fc.IsPrimitive(f, []uint32{1, 1, 0, 1})\nfmt.Println(v, err)",
    "first_irreducible": F2
    + (
        "out := make([]uint32, 4)\nn, err := fc.FirstIrreducible(f, 3, "
        "out)\nfmt.Println(out[:n], err)"
    ),
    "first_primitive": F2
    + (
        "out := make([]uint32, 4)\nn, err := fc.FirstPrimitive(f, 3, "
        "out)\nfmt.Println(out[:n], err)"
    ),
    "count_irreducible": F2 + "v, err := fc.CountIrreducible(f, 4)\nfmt.Println(v, err)",
    "count_primitive": F2 + "v, err := fc.CountPrimitive(f, 4)\nfmt.Println(v, err)",
    "squarefree_factorization": facs(F2, "fc.SquarefreeFactorization(f, []uint32{1, 0, 1}, out)"),
    "distinct_degree_factorization": facs(
        F2, "fc.DistinctDegreeFactorization(f, []uint32{1, 0, 0, 1}, out)"
    ),
    "equal_degree_factorization": facs(
        F3, "fc.EqualDegreeFactorization(f, []uint32{2, 0, 1}, 1, out)"
    ),
    "factor": facs(F2, "fc.NewFactor(f, []uint32{1, 0, 0, 1}, out)"),
    "hamming_encode": "w, err := fc.HammingEncode(3, 5)\nfmt.Println(w, err)",
    "hamming_syndrome": (
        "w, _ := fc.HammingEncode(3, 5)\ns, err := fc.HammingSyndrome(3, w^4)\nfmt.Println(s, err)"
    ),
    "hamming_decode": dec("w, _ := fc.HammingEncode(3, 5)\nd, err := fc.HammingDecode(3, w^4)"),
    "extended_hamming_encode": "w, err := fc.ExtendedHammingEncode(3, 5)\nfmt.Println(w, err)",
    "extended_hamming_decode": dec(
        "w, _ := fc.ExtendedHammingEncode(3, 5)\nd, err := fc.ExtendedHammingDecode(3, w^4)"
    ),
    "bch_generator": "g, err := fc.BchGenerator(3, 11, 1)\nfmt.Println(g, err)",
    "bch_dimension": "k, err := fc.BchDimension(3, 11, 1)\nfmt.Println(k, err)",
    "bch_encode": "w, err := fc.BchEncode(3, 11, 1, 5)\nfmt.Println(w, err)",
    "bch_syndromes": (
        "w, _ := fc.BchEncode(3, 11, 1, 5)\nout := make([]uint32, 2)\nerr "
        ":= fc.BchSyndromes(3, 11, 1, w^2, out)\nfmt.Println(out, err)"
    ),
    "bch_decode": dec("w, _ := fc.BchEncode(3, 11, 1, 5)\nd, err := fc.BchDecode(3, 11, 1, w^2)"),
    "qr_generators": "a, b, err := fc.QrGenerators(7)\nfmt.Println(a, b, err)",
    "cyclic_encode": (
        "a, _, _ := fc.QrGenerators(7)\nw, err := fc.CyclicEncode(7, a, 5)\nfmt.Println(w, err)"
    ),
    "rs_generator": F7
    + (
        "out := make([]uint32, 3)\nn, err := fc.RsGenerator(f, 6, 4, 3, "
        "out)\nfmt.Println(out[:n], err)"
    ),
    "rs_encode": F7
    + (
        "out := make([]uint32, 6)\nerr := fc.RsEncode(f, 6, 4, 3, "
        "[]uint32{1, 2, 3, 4}, out)\nfmt.Println(out, err)"
    ),
    "rs_syndromes": F7
    + (
        "word := make([]uint32, 6)\n_ = fc.RsEncode(f, 6, 4, 3, "
        "[]uint32{1, 2, 3, 4}, word)\nword[2] = f.Add(word[2], 1)\nout := "
        "make([]uint32, 2)\nerr := fc.RsSyndromes(f, 6, 4, 3, word, out)\nfmt.Println(out, err)"
    ),
    "rs_decode": F7
    + (
        "word := make([]uint32, 6)\n_ = fc.RsEncode(f, 6, 4, 3, "
        "[]uint32{1, 2, 3, 4}, word)\nword[2] = f.Add(word[2], 1)\nout := "
        "make([]uint32, 6)\nn, err := fc.RsDecode(f, 6, 4, 3, word, out)\nfmt.Println(out, n, err)"
    ),
    "rs_decode_erasures": F7
    + (
        "word := make([]uint32, 6)\n_ = fc.RsEncode(f, 6, 4, 3, "
        "[]uint32{1, 2, 3, 4}, word)\nword[1], word[2] = 0, f.Add(word[2], "
        "1)\nout := make([]uint32, 6)\nn, err := fc.RsDecodeErasures(f, 6, "
        "4, 3, word, []int{1}, out)\nfmt.Println(out, n, err)"
    ),
    "rm_dimension": "k, err := fc.RmDimension(1, 3)\nfmt.Println(k, err)",
    "rm_generator": (
        "rows := make([]uint64, 4)\nn, err := fc.RmGenerator(1, 3, "
        "rows)\nfmt.Println(rows[:n], err)"
    ),
    "rm_encode": "w, err := fc.RmEncode(1, 3, 5)\nfmt.Println(w, err)",
    "rm_decode": dec("w, _ := fc.RmEncode(1, 3, 5)\nd, err := fc.RmDecode(1, 3, w^1)"),
    "rm1_decode_ml": dec("w, _ := fc.RmEncode(1, 3, 5)\nd, err := fc.Rm1DecodeMl(3, w^1)"),
    "rm1_decode_soft": dec("d, err := fc.Rm1DecodeSoft(3, []int32{7, -5, 6, -4, 5, 6, -3, 4})"),
    "sphere_volume": "v, err := fc.SphereVolume(2, 7, 1)\nfmt.Println(v, err)",
    "singleton_bound": "v, err := fc.SingletonBound(2, 7, 3)\nfmt.Println(v, err)",
    "hamming_bound": "v, err := fc.HammingBound(2, 7, 3)\nfmt.Println(v, err)",
    "gilbert_varshamov_bound": "v, err := fc.GilbertVarshamovBound(2, 7, 3)\nfmt.Println(v, err)",
    "plotkin_bound": "v, err := fc.PlotkinBound(7, 4)\nfmt.Println(v, err)",
    "griesmer_length": "v, err := fc.GriesmerLength(2, 4, 3)\nfmt.Println(v, err)",
    "weight_distribution": F2
    + (
        "out := make([]uint64, 8)\ngen := []uint32{1, 1, 0, 1, 0, 0, 0, 0, "
        "1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1}\nerr "
        ":= fc.WeightDistribution(f, 7, 4, gen, out)\nfmt.Println(out, err)"
    ),
    "ntt": (
        "f, _ := fc.NewFp(17)\ndata := []uint32{1, 2, 3, 4}\n"
        "err := fc.Ntt(f, data, 4)\nfmt.Println(data, err)"
    ),
    "intt": (
        "f, _ := fc.NewFp(17)\ndata := []uint32{10, 7, 15, 6}\n"
        "err := fc.Intt(f, data, 4)\nfmt.Println(data, err)"
    ),
    "convolve_mod": (
        "f, _ := fc.NewFp(17)\na := []uint32{1, 2}\nb := []uint32{3, 4, 5}\n"
        "out := make([]uint32, 4)\nscratch := make([]uint32, 4)\n"
        "n, err := fc.ConvolveMod(f, a, b, out, scratch)\nfmt.Println(out[:n], err)"
    ),
    "convolve_cyclic_mod": (
        "f, _ := fc.NewFp(17)\nout := make([]uint32, 2)\nscratch := make([]uint32, 2)\n"
        "err := fc.ConvolveCyclicMod(f, []uint32{1, 2}, []uint32{3, 4}, out, scratch)\n"
        "fmt.Println(out, err)"
    ),
    "krawtchouk": "v, err := fc.Krawtchouk(2, 7, 2, 3)\nfmt.Println(v, err)",
    "macwilliams": (
        "out := make([]uint64, 8)\nerr := fc.Macwilliams(2, 7, 4, "
        "[]uint64{1, 0, 0, 7, 7, 0, 0, 1}, out)\nfmt.Println(out, err)"
    ),
}

KIND = [
    (
        "ErrBufferTooSmall",
        "BufferTooSmallError",
        r"too short",
        ("Give a longer output list. The error names the list and the size that it needs."),
    ),
    (
        "ErrDecodingFailure",
        "DecodingFailureError",
        r"decoding failure|more than `t`",
        ("The word has more damage than the code can repair. Read or send the word again."),
    ),
    (
        "ErrOverflow",
        "OverflowError",
        ("too large for a 128|result is too large|too many codewords|degree above 64"),
        "Use smaller inputs, so that the exact result fits in the result type.",
    ),
    (
        "ErrNoInverse",
        "NoInverseError",
        r"no inverse|is zero|`[ab]` is 0",
        "Use a value that is not zero.",
    ),
    (
        "ErrNoValue",
        "NoValueError",
        r"no order|does not hold",
        "Use inputs for which the result exists.",
    ),
    (
        "ErrInvalidInput",
        "InvalidInputError",
        ("not valid|outside|not a prime|below 2|not monic|below "
            "1|constant|repeated|not irreducible|zero polynomial|wrong "
            "length|not below|too large|too many|does not divide|not primitive|not the|`m`"),
        ("Change the input that the error names (its `Name` field) to a "
            "value inside the limits of the Inputs table."),
    ),
]


def parse_params(ps: str) -> list[tuple[str, str]]:
    """Expand grouped Go parameter names into name/type pairs."""
    out, pending = [], []
    for part in [x.strip() for x in ps.split(",") if x.strip()]:
        bits = part.split(None, 1)
        if len(bits) == 1:
            pending.append(bits[0])
        else:
            out.extend((n, bits[1]) for n in pending)
            pending = []
            out.append((bits[0], bits[1]))
    return out


def input_items(text: str) -> dict[str, str]:
    """Extract parameter descriptions from the shared input paragraph."""
    items = {}
    for item in re.split(r";\s*", text.rstrip(".")):
        m = re.match(r"((?:`[^`]+`(?:,| and)? ?)+)(.*)", item)
        if not m:
            continue
        desc = m.group(2).strip().lstrip(",").strip()
        for n in re.findall(r"`([^`]+)`", m.group(1)):
            items[n] = desc
    return items


group_of, cur = {}, ""
for m in re.finditer(r"^(## [^\n]+|### [^\n]+)", ref_text, re.MULTILINE):
    t = m.group(1)
    if t.startswith("## "):
        cur = t[3:]
    else:
        group_of[t[4:].strip("`")] = cur
group_of.update(
    {
        "rs_decode_erasures": "Reed-Solomon codes",
        "rm1_decode_ml": "Reed-Muller codes",
        "rm1_decode_soft": "Reed-Muller codes",
        "count_irreducible": "Factoring and irreducible polynomials",
        "count_primitive": "Factoring and irreducible polynomials",
        "qr_generators": "BCH codes",
        "cyclic_encode": "BCH codes",
    }
)
after = {
    "rs_decode": "rs_decode_erasures",
    "rm_decode": "rm1_decode_ml",
    "rm1_decode_ml": "rm1_decode_soft",
    "first_primitive": "count_irreducible",
    "count_irreducible": "count_primitive",
    "bch_decode": "qr_generators",
    "qr_generators": "cyclic_encode",
}
final = []


for k in secs:
    if k not in final and k not in EXTRA:
        final.append(k)
        following = k
        while following in after:
            following = after[following]
            final.append(following)


parts, index_rows, snips = [], [], []
not_in_go = set()
for line in Path("go/README.md").read_text().splitlines():
    if line.startswith("Not in this language:"):
        not_in_go.update(n.strip() for n in line.split(":", 1)[1].split(","))
final = [key for key in final if key not in not_in_go]
for key in final:
    gh, recv, gname = gomap(key)
    sig = signature(recv, gname)
    if sig is None:
        sys.exit(f"no go function for {key} -> {gname}")
    sigline, params, results, rname = sig
    if key in secs:
        b = secs[key]
        fields = []
        for label in ("In plain words:", "Inputs:", "Result:", "It fails when:", "Method:"):
            m = re.search(r"\*\*" + re.escape(label) + r"\*\*\s*(.+?)(?:\n\s*\n|\Z)", b, re.DOTALL)
            fields.append(" ".join(m.group(1).split()) if m else "")
        plain, inputs, result, fails, method = fields
    else:
        plain = EXTRA[key]
        inputs, result, fails, method = XD[key]
    items = input_items(inputs)
    rows = []
    if recv:
        rows.append(
            (
                rname,
                recv,
                "none",
                "the "
                + ("prime field" if recv == "Fp" else "extension field")
                + " value that you call the method on",
            )
        )
    for n, t in parse_params(params):
        d = items.get(n, "") or ("the field" if t == "Fp" else "")
        if n in ("out", "rows", "q", "r") and "[]" in t:
            unit = "list for the result"
        else:
            unit = next(
                (
                    label
                    for typ, label in (
                        ("[]uint32", "field elements"),
                        ("[]uint64", "word counts"),
                        ("[]int32", "reliability"),
                    )
                    if typ in t
                ),
                {"[]int": "positions", "Fp": "none"}.get(t, "none (a plain number)"),
            )
        rows.append((n, t, unit, d))
    lines = [
        f"### `{gh}`",
        "",
        "- **In plain words:** " + plain,
        "",
        f"- **Call:** `{sigline}`",
        "",
    ]
    if rows:
        lines += [
            "- **Inputs:**",
            "",
            "| Name | Type | Unit | Meaning and limits |",
            "|---|---|---|---|",
        ]
        for n, t, u, d in rows:
            lines.append(
                "| `{}` | `{}` | {} | {} |".format(
                    n, t, u, (d[:1].upper() + d[1:]).replace("|", "/") or "See the plain words."
                )
            )
        lines.append("")
    else:
        lines += ["- **Inputs:** none.", ""]
    rtype = results.strip()
    lines += [
        "- **Result:** {}. {}".format(f"Go type `{rtype}`" if rtype else "No value", result),
        "",
    ]
    if "BinaryDecoded" in rtype:
        lines += [
            "  - `Codeword`: the corrected codeword, as bits in a `uint64`.",
            "  - `Message`: the message in that codeword, as bits in a `uint64`.",
            "  - `Errors`: the number of bits that were wrong, a `uint32`.",
            "",
        ]
    if "[]Factor" in params:
        lines += [
            ("  - Each `Factor` has `Poly()` (the coefficients, lowest power "
                "first), `Len` (how many) and `Multiplicity` (the power, or the "
                "common degree of the factors)."),
            "",
        ]
    if "error" in results:
        if re.search(r"does not fail", fails):
            el = ["  - This function gives no error for valid inputs."]
        else:
            el, used = [], set()
            for sent, typ, pat, fix in KIND:
                if re.search(pat, fails) and sent not in used:
                    used.add(sent)
                    el.append(
                        (
                            "  - `{}` (type `*{}`): {} Test with `errors.Is(err, fc.{})`. To "
                            "correct it: {}"
                        ).format(
                            sent,
                            typ,
                            "Cause: " + fails.rstrip(".") + "."
                            if not el
                            else "Cause: see above.",
                            sent,
                            fix,
                        )
                    )
            if not el:
                el = ["  - `ErrInvalidInput` (type `*InvalidInputError`): " + fails]
    else:
        el = ["  - This function gives no error."]
    lines += ["- **Errors:**", "", *el, ""]
    lines += ["- **Example:**", "", "```go", EX[key], "```", "", f"@@OUT{len(snips)}@@", ""]
    snips.append(EX[key])
    lines += ["- **Method:** " + method, ""]
    parts.append((group_of[key], "\n".join(lines)))
    index_rows.append((gh, plain))

prog = [
    "package main",
    "",
    "import (",
    '\t"fmt"',
    "",
    '\tfc "ricemath.com/finite-fields-codes"',
    ")",
    "",
]
for i, code in enumerate(snips):
    prog.append("func ex{}() {{\n{}\n}}\n".format(i, "\n".join("\t" + x for x in code.split("\n"))))
prog.append("func main() {")
prog.extend(f'\tfmt.Println("@@{i}@@")\n\tex{i}()' for i in range(len(snips)))
prog.append("}")
d = G / "run"
shutil.rmtree(d, ignore_errors=True)
d.mkdir(parents=True)
(d / "main.go").write_text("\n".join(prog))
(d / "go.mod").write_text(
    ("module run\n\ngo 1.24\n\nrequire ricemath.com/finite-fields-codes "
        "v0.0.0\n\nreplace ricemath.com/finite-fields-codes => ")
    + ROOT
    + "/go\n"
)


async def _run_go(directory: Path) -> subprocess.CompletedProcess[str]:
    """Run Go examples with a resolved executable and capture both text streams."""
    go = shutil.which("go")
    if go is None:
        sys.exit("go executable not found")
    process = await asyncio.create_subprocess_exec(
        go,
        "run",
        ".",
        cwd=directory,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await process.communicate()

    # Match subprocess text mode's default encoding and universal newlines.
    with (
        io.TextIOWrapper(io.BytesIO(stdout)) as output,
        io.TextIOWrapper(io.BytesIO(stderr)) as errors,
    ):
        return subprocess.CompletedProcess(
            [go, "run", "."], process.returncode, output.read(), errors.read()
        )


r = asyncio.run(_run_go(d))
if r.returncode:
    print(r.stderr)
    sys.exit(1)
outs = {
    int(m.group(1)): m.group(2).rstrip("\n")
    for m in re.finditer(r"@@(\d+)@@\n(.*?)(?=@@\d+@@\n|\Z)", r.stdout, re.DOTALL)
}

sys.path.insert(0, ROOT + "/tools")
cp = importlib.import_module("check_pages")

text = (G / "head.md").read_text(encoding="utf-8")
text = text.replace("@@LANGS@@", cp.LANGUAGES_LINE)
text = text.replace(
    "@@PLAIN@@", re.search(r"## In plain words\n\n(.*?)\n\n", ref_text, re.DOTALL).group(1)
)
idx = ["| Function | What it does |", "|---|---|"]
for gh, plain in index_rows:
    anchor = re.sub(r"[^a-z0-9 _-]", "", gh.lower()).replace(" ", "-")
    idx.append("| [`{}`](#{}) | {} |".format(gh, anchor, plain.split(". ")[0].rstrip(".") + "."))
qd = G / "qs2"
shutil.rmtree(qd, ignore_errors=True)
qd.mkdir(parents=True)
code2 = (G / "qs2.go").read_text(encoding="utf-8")
(qd / "main.go").write_text(code2)
(qd / "go.mod").write_text((d / "go.mod").read_text().replace("module run", "module qs"))
r2 = asyncio.run(_run_go(qd))
text = text.replace("@@QS2CODE@@", code2.rstrip("\n")).replace(
    "@@QS2OUT@@", (r2.stdout + r2.stderr).rstrip("\n")
)
text = text.replace("@@INDEX@@", "\n".join(idx))
sec = []
sec.extend(p for _g, p in parts)
body = "\n".join(sec)
for i in range(len(snips)):
    body = body.replace(f"@@OUT{i}@@", "```text\n" + outs[i] + "\n```")
text = text.replace("@@SECTIONS@@", body)
Path("go/README.md").write_text(
    text + "\n" + (G / "tail.md").read_text(encoding="utf-8").replace("@@FOOTER@@", cp.FOOTER),
    encoding="utf-8",
)
print("ok", len(snips))
