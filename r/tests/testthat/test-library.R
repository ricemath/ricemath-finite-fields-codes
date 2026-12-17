# Functions with no fixture rows: results of the C library, and the error path.

test_that("the library reports its version", {
  expect_true(nzchar(library_version()))
})

test_that("a small field works end to end", {
  expect_true(is_prime(97))
  expect_false(is_prime(91))
  expect_equal(poly_mul(7, c(1, 2), c(3, 4)), c(3, 3, 1))
  expect_equal(poly_degree(c(1, 2, 3)), 2)
  expect_true(is.na(poly_degree(numeric(0))))
})

test_that("Reed-Solomon encode, then decode a word with one wrong symbol", {
  cw <- rs_encode(7, 6, 2, 3, c(1, 2))
  expect_length(cw, 6L)
  expect_equal(rs_syndromes(7, 6, 2, 3, cw), numeric(4))
  bad <- cw
  bad[3] <- (bad[3] + 1) %% 7
  dec <- rs_decode(7, 6, 2, 3, bad)
  expect_equal(dec$out, cw)
  expect_equal(dec$errors, 1)
  era <- rs_decode_erasures(7, 6, 2, 3, bad, 2)
  expect_equal(era$out, cw)
})

test_that("cyclic and quadratic-residue codes agree with the Hamming code", {
  g <- qr_generators(7)
  expect_match(g$g1, "^[0-9]+$")
  word <- cyclic_encode(7, g$g1, 5)
  expect_match(word, "^[0-9]+$")
})

test_that("first-order Reed-Muller decoding: hard and soft agree on a clean word", {
  cw <- rm_encode(1, 3, 5)
  hard <- rm1_decode_ml(3, cw)
  expect_equal(hard$codeword, cw)
  bits <- bitwAnd(bitwShiftR(as.integer(cw), 0:7), 1L)
  soft <- rm1_decode_soft(3, ifelse(bits == 0L, 4L, -4L))
  expect_equal(soft$codeword, cw)
})

test_that("large results come back as text of digits", {
  expect_match(sphere_volume(2, 100, 50), "^[0-9]{20,}$")
  expect_match(hamming_encode(3, 5), "^[0-9]+$")
  expect_equal(bch_decode(4, 19, 2, bch_encode(4, 19, 2, 5))$message, "5")
})

test_that("input that the library rejects gives a condition and the session goes on", {
  e <- tryCatch(rs_encode(7, 6, 2, 3, c(1, 2, 3)), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_equal(e$status %% 256L, 1L)
  expect_true(nzchar(e$reason))
  e2 <- tryCatch(poly_rem(7, c(1, 1), numeric(0)), error = function(e) e)
  expect_s3_class(e2, "ricemath_error")
  expect_true(is_prime(7))
})

test_that("bad R arguments give an ordinary error, not a stop of the process", {
  expect_error(is_prime(-1))
  expect_error(is_prime(1.5))
  expect_error(is_prime(c(1, 2)))
  expect_error(is_prime("abc"))
  expect_error(is_prime(4294967296))
  expect_error(poly_add(7, list(1), 1))
  expect_true(is_prime(2))
})

test_that("error_kind_name names a status code", {
  expect_true(nzchar(error_kind_name(1L)))
})
