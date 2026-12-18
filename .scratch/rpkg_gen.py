"""Write the files of the R package from the function list of R/functions.R."""

import re
from pathlib import Path

root = Path("r")
src = (root / "R/functions.R").read_text()
src = src.replace("\nfactor <- function(field, f)", "\npoly_factor <- function(field, f)")
(root / "R/functions.R").write_text(src)
names = re.findall(r"^([a-z][a-z0-9_]*) <- function", src, re.MULTILINE)
ns = "".join(f"export({n})\n" for n in names)
ns += 'useDynLib(ricemathfinitefieldscodes, .registration = TRUE, .fixes = "C_")\n'
(root / "NAMESPACE").write_text(ns)
rd = "\\name{ricemathfinitefieldscodes}\n\\alias{ricemathfinitefieldscodes}\n"
rd += "".join(f"\\alias{{{n}}}\n" for n in names)
rd += r"""\title{Finite fields and error-correcting codes}
\description{
Functions over prime fields, polynomials, Reed-Solomon, BCH, Hamming and Reed-Muller and
quadratic-residue codes, weight distributions and code bounds. Each function calls the
C library of this project. Whole numbers of 64 bits and more are text of decimal digits.
}
\usage{
is_prime(n)
poly_add(field, a, b)
rs_encode(field, n, k, alpha, message)
hamming_encode(r, message)
library_version()
}
\arguments{
\item{n, field, a, b, k, alpha, message, r}{Whole numbers, or lists of whole numbers.
A list of coefficients has the lowest power first. A number above 2^53 is written as text.}
}
\value{
A number, a text of digits, a logical, a list of numbers or a named list. When the library
refuses its input, the function stops with a condition of class \code{ricemath_error}. The
condition has the fields \code{status}, \code{kind}, \code{field} and \code{reason}.
}
\examples{
is_prime(97)
poly_mul(7, c(1, 2), c(3, 4))
}
"""
(root / "man/ricemathfinitefieldscodes.Rd").write_text(rd)
(root / "DESCRIPTION").write_text(
    """Package: ricemathfinitefieldscodes
Type: Package
Title: Finite Fields and Error-Correcting Codes
Version: 0.1.0
Authors@R: person("Kevin J.", "Rice", role = c("aut", "cre", "cph"))
Description: Prime-field polynomials, factorization, Reed-Solomon, BCH, Hamming and """
    """Reed-Muller codes, weight distributions and code bounds. Calls the C library of the """
    """ricemath-finite-fields-codes project.
License: MIT + file LICENSE
SystemRequirements: GNU make, the C library ricemath_finite_fields_codes_capi """
    """(set RICEMATH_FFC_INCLUDE and RICEMATH_FFC_LIBDIR)
Encoding: UTF-8
Suggests: testthat (>= 3.0.0)
Config/testthat/edition: 3
"""
)
(root / "LICENSE").write_text("YEAR: 2026\nCOPYRIGHT HOLDER: Kevin J. Rice\n")
(root / "src/Makevars").write_text(
    """# The C library: the header folder and the library folder come from the environment.
RICEMATH_FFC_INCLUDE ?= /usr/local/include
RICEMATH_FFC_LIBDIR ?= /usr/local/lib
PKG_CPPFLAGS = -I"$(RICEMATH_FFC_INCLUDE)"
PKG_LIBS = -L"$(RICEMATH_FFC_LIBDIR)" -lricemath_finite_fields_codes_capi """
    """-Wl,-rpath,"$(RICEMATH_FFC_LIBDIR)"
"""
)
(root / ".Rbuildignore").write_text("^.*\\.o$\n^.*\\.so$\n")
(root / ".gitignore").write_text("*.o\n*.so\n")
(root / "tests/testthat.R").write_text(
    'library(testthat)\nlibrary(ricemathfinitefieldscodes)\ntest_check("ricemathfinitefieldscodes")\n'
)
print(len(names), "functions")
