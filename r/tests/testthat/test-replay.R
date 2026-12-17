# Given a case of the repository fixtures, when the R function runs, then its result text equals
# the fixture text, or the condition has the fixture error kind. Offline and under one second.

fixture_path <- function() {
  p <- Sys.getenv("RICEMATH_FFC_FIXTURES")
  if (!nzchar(p)) stop("RICEMATH_FFC_FIXTURES must name the fixture file")
  p
}

num_text <- function(x) if (is.character(x)) x else sprintf("%.0f", x)
vec_text <- function(v) paste0("[", paste(vapply(v, num_text, ""), collapse = ","), "]")

result_text <- function(res, out) {
  if (startsWith(out, "value=")) {
    if (is.logical(res)) return(paste0("value=", if (res) "true" else "false"))
    if (is.na(res)) return("value=none")
    return(paste0("value=", num_text(res)))
  }
  if (is.list(res) && !is.null(names(res))) {
    if (all(c("q", "r") %in% names(res))) {
      return(paste0("q=", vec_text(res$q), ";r=", vec_text(res$r)))
    }
    if ("codeword" %in% names(res)) {
      return(paste0("codeword=", res$codeword, ";message=", res$message, ";errors=", num_text(res$errors)))
    }
    return(paste0("out=", vec_text(res$out), ";errors=", num_text(res$errors)))
  }
  if (is.list(res)) {
    if (length(res) == 0L) return("factors=-")
    parts <- vapply(res, function(f) paste0(vec_text(f$coeffs), "^", num_text(f$multiplicity)), "")
    return(paste0("factors=", paste(parts, collapse = "|")))
  }
  paste0(if (startsWith(out, "rows=")) "rows=" else "out=", vec_text(res))
}

parse_args <- function(text) {
  parts <- strsplit(text, ";", fixed = TRUE)[[1]]
  lapply(parts, function(p) {
    v <- sub("^[^=]*=", "", p)
    if (startsWith(v, "[")) {
      inner <- substr(v, 2L, nchar(v) - 1L)
      if (nchar(inner) == 0L) character(0) else strsplit(inner, ",", fixed = TRUE)[[1]]
    } else {
      v
    }
  })
}

function_name <- function(full) {
  parts <- strsplit(full, "::", fixed = TRUE)[[1]]
  if (parts[1] == "poly") return(paste0("poly_", parts[2]))
  if (parts[2] == "factor") return("poly_factor")
  parts[2]
}

squash <- function(s) gsub("[^a-z]", "", tolower(s))

test_that("every fixture row of a function of the package gives the fixture result", {
  lines <- readLines(fixture_path())
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  rows <- strsplit(lines, "\t", fixed = TRUE)
  ns <- asNamespace("ricemathfinitefieldscodes")
  checked <- 0L
  bad <- character(0)
  for (r in rows[-1L]) {
    name <- function_name(r[1])
    if (!exists(name, envir = ns, inherits = FALSE)) next
    fn <- get(name, envir = ns)
    args <- if (nzchar(r[3])) parse_args(r[3]) else list()
    got <- tryCatch(do.call(fn, args), error = function(e) e)
    checked <- checked + 1L
    if (r[4] != "-") {
      want_kind <- sub(":.*$", "", r[4])
      ok <- inherits(got, "ricemath_error") && squash(got$kind) == squash(want_kind)
    } else {
      ok <- !inherits(got, "error") && identical(result_text(got, r[5]), r[5])
    }
    if (!ok && length(bad) < 10L) {
      bad <- c(bad, paste0(r[1], " [", r[2], "] ", r[3], " want ", r[4], " ", r[5], " got ",
                           if (inherits(got, "error")) conditionMessage(got) else result_text(got, r[5])))
    }
  }
  expect_gt(checked, 1000L)
  expect_equal(bad, character(0))
})

test_that("each function of the header that the fixtures cover is replayed", {
  lines <- readLines(fixture_path())
  fns <- unique(vapply(strsplit(lines[!startsWith(lines, "#") & nzchar(lines)][-1L], "\t", fixed = TRUE),
                       function(r) function_name(r[1]), ""))
  ns <- asNamespace("ricemathfinitefieldscodes")
  present <- fns[vapply(fns, exists, NA, envir = ns, inherits = FALSE)]
  expect_gt(length(present), 40L)
})
