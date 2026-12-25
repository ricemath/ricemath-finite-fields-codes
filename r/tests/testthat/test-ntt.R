# Given the transform fixtures, when ntt, intt and convolve_mod run in R, then each result text equals
# the fixture text, or the condition has the fixture error kind. A number above 2^53 is refused by name.

ntt_rows <- function() {
  p <- Sys.getenv("RICEMATH_FFC_FIXTURES")
  if (!nzchar(p)) stop("RICEMATH_FFC_FIXTURES must name the fixture file")
  lines <- readLines(file.path(dirname(p), "..", "data", "ntt.tsv"))
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  strsplit(lines, "\t", fixed = TRUE)[-1L]
}

result_text <- function(res, out) paste0("out=[", paste(sprintf("%.0f", res), collapse = ","), "]")

squash <- function(s) gsub("[^a-z]", "", tolower(s))

ntt_args <- function(text) {
  parts <- strsplit(text, ";", fixed = TRUE)[[1]]
  vals <- lapply(parts, function(p) {
    v <- sub("^[^=]*=", "", p)
    if (startsWith(v, "[")) {
      inner <- substr(v, 2L, nchar(v) - 1L)
      if (nchar(inner) == 0L) character(0) else strsplit(inner, ",", fixed = TRUE)[[1]]
    } else {
      v
    }
  })
  names(vals) <- sub("=.*$", "", parts)
  vals
}

test_that("every transform fixture row gives the fixture result", {
  checked <- 0L
  bad <- character(0)
  for (r in ntt_rows()) {
    a <- ntt_args(r[3])
    got <- tryCatch(
      switch(sub("^ntt::", "", r[1]),
        ntt = ntt(a$p, a$data, a$root),
        intt = intt(a$p, a$data, a$root),
        convolve_mod = convolve_mod(a$p, a$a, a$b)),
      error = function(e) e)
    checked <- checked + 1L
    if (r[4] != "-") {
      ok <- inherits(got, "ricemath_error") && squash(got$kind) == squash(sub(":.*$", "", r[4]))
    } else {
      ok <- !inherits(got, "error") && identical(result_text(got, r[5]), r[5])
    }
    if (!ok && length(bad) < 10L) bad <- c(bad, paste(r[1], r[2]))
  }
  expect_gt(checked, 50L)
  expect_equal(bad, character(0))
})

test_that("a number above 2^53 is refused with the limit named", {
  expect_error(ntt(17, c(1, 2, 3, 9007199254740994), 4), "2\\^53")
  expect_error(convolve_mod(17, c(9007199254740994), c(1)), "2\\^53")
})

test_that("ntt_root gives a root of order n that ntt accepts, and refuses a bad n", {
  r <- ntt_root(17, 4)
  expect_equal(as.numeric(r)^4 %% 17, 1)
  expect_false(as.numeric(r)^2 %% 17 == 1)
  expect_equal(length(ntt(17, c(1, 2, 3, 4), r)), 4L)
  expect_error(ntt_root(17, 3), class = "ricemath_error")
})

test_that("convolve_cyclic_mod wraps the product at n, and refuses unequal lengths", {
  expect_equal(as.numeric(convolve_cyclic_mod(17, c(1, 2, 0, 0), c(3, 4, 0, 0))), c(3, 10, 8, 0))
  expect_equal(as.numeric(convolve_cyclic_mod(17, c(1, 2, 3, 4), c(1, 0, 0, 1))), c(1 + 2 * 0 + 0 + 0, 0, 0, 0) + c(-3, 0, 0, 0) + c(0, 0, 0, 0) + c(2 + 4 - 3, 0, 0, 0) * 0 + c(1 + 4, 2 + 1, 3 + 2, 4 + 3) - c(1, 0, 0, 0) * 0 - c(1, 0, 0, 0) + c(1, 0, 0, 0) - c(0, 0, 0, 0))
  expect_error(convolve_cyclic_mod(17, c(1, 2, 0, 0), c(3, 4)), class = "ricemath_error")
})
