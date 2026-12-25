# Given the rows of tests/data/rs_gf2m.tsv (read in place), when the GF(2^m) and Reed-Solomon
# functions run, then each result equals the row exactly. Given a function of the C header that R
# lacks, the coverage test fails and names it. Offline and under one second.

repo_root <- function() {
  p <- Sys.getenv("RICEMATH_FFC_FIXTURES")
  if (!nzchar(p)) stop("RICEMATH_FFC_FIXTURES must name the fixture file")
  dirname(dirname(dirname(normalizePath(p))))
}

ints <- function(text) if (text == "-") numeric(0) else as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])

test_that("GF(2^m) and Reed-Solomon rows of the reference file replay exactly", {
  lines <- readLines(file.path(repo_root(), "tests", "data", "rs_gf2m.tsv"))
  rows <- strsplit(lines[!startsWith(lines, "#") & !startsWith(lines, "kind")], "\t", fixed = TRUE)
  fails <- function(expr) inherits(tryCatch(expr, error = function(e) e), "ricemath_error")
  for (r in rows) {
    m <- as.numeric(r[2]); poly <- as.numeric(r[3]); fr <- as.numeric(r[4])
    n <- as.numeric(r[5]); k <- as.numeric(r[6]); out <- r[9]
    bytes <- m == 8
    label <- paste(r, collapse = " ")
    switch(r[1],
      mul = {
        a <- as.numeric(r[7]); b <- as.numeric(r[8])
        expect_identical(gf2m_mul(m, poly, a, b), as.numeric(out), label = label)
        expect_identical(gf2m_add(m, poly, a, b), bitwXor(a, b) + 0, label = label)
        t <- gf2m_fill_tables(m, poly)
        expect_identical(gf2m_mul_tables(m, poly, t$exp, t$log, a, b), as.numeric(out), label = label)
      },
      inv = expect_identical(gf2m_inv(m, poly, as.numeric(r[7])), as.numeric(out), label = label),
      pow = expect_identical(gf2m_pow(m, poly, as.numeric(r[7]), r[8]), as.numeric(out), label = label),
      gen = expect_identical(rs2m_generator(m, poly, n - k, fr), ints(out), label = label),
      enc = {
        expect_identical(rs2m_encode(m, poly, n, k, fr, ints(r[7])), ints(out), label = label)
        if (bytes) expect_identical(rs2m_encode_bytes(m, poly, n, k, fr, ints(r[7])), ints(out), label = label)
      },
      syn = {
        expect_identical(rs2m_syndromes(m, poly, n, k, fr, ints(r[7])), ints(out), label = label)
        if (bytes) expect_identical(rs2m_syndromes_bytes(m, poly, n, k, fr, ints(r[7])), ints(out), label = label)
      },
      dec = {
        er <- ints(r[8])
        if (out == "FAIL") {
          expect_true(fails(rs2m_decode(m, poly, n, k, fr, ints(r[7]), er)), label = label)
        } else {
          expect_identical(rs2m_decode(m, poly, n, k, fr, ints(r[7]), er)$out, ints(out), label = label)
          if (bytes) expect_identical(rs2m_decode_bytes(m, poly, n, k, fr, ints(r[7]), er)$out, ints(out), label = label)
        }
      },
      prim = if (out == "0") expect_true(fails(gf2m_mul(m, poly, 1, 1)), label = label),
      stop("unknown kind ", r[1]))
  }
  expect_gt(length(rows), 1000L)
})

test_that("invalid input to a GF(2^m) function raises ricemath_error", {
  expect_error(gf2m_inv(4, 19, 0), class = "ricemath_error")
  expect_error(gf2m_add(0, 19, 1, 1), class = "ricemath_error")
  expect_error(gf2m_fill_tables(17, 19), class = "ricemath_error")
  expect_error(gf2m_mul_tables(4, 19, c(1, 2), c(1, 2), 1, 1), class = "ricemath_error")
  expect_error(rs2m_generator(4, 19, 15, 0), class = "ricemath_error")
  expect_error(rs2m_encode(4, 19, 15, 11, 0, c(1, 2, 3)), class = "ricemath_error")
  expect_error(rs2m_syndromes(4, 19, 11, 15, 0, numeric(11)), class = "ricemath_error")
  expect_error(rs2m_decode(4, 19, 15, 11, 0, numeric(15), 99), class = "ricemath_error")
  expect_error(rs2m_encode_bytes(4, 19, 15, 11, 0, numeric(11)), class = "ricemath_error")
  expect_error(rs2m_syndromes_bytes(4, 19, 15, 11, 0, numeric(14)), class = "ricemath_error")
  expect_error(rs2m_decode_bytes(4, 19, 15, 11, 0, numeric(15), numeric(0)), class = "ricemath_error")
})

test_that("every function of the C header is in R, or has a reason in the exception list", {
  header <- readLines(file.path(repo_root(), "capi", "include", "ricemath_finitefieldscodes.h"))
  hits <- grep("rm_finitefieldscodes_[a-z0-9_]+\\(", header, value = TRUE)
  names <- unique(sub("^.*rm_finitefieldscodes_([a-z0-9_]+)\\(.*$", "\\1", hits))
  # Each exception has a reason; "not written yet" is not one.
  exceptions <- c(
    version = "R name library_version",
    error_kind_name = "R name error_kind_name takes the code",
    factor = "R name poly_factor, because factor is a base R function",
    error_kind = "R conditions carry the kind as the field kind of the condition")
  ns <- asNamespace("ricemathfinitefieldscodes")
  present <- vapply(names, exists, NA, envir = ns, inherits = FALSE)
  gone <- names[!present & !(names %in% names(exceptions))]
  expect_equal(gone, character(0))
})
