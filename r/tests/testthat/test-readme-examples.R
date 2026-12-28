# The examples of r/README.md run in order, in one new environment.
# The installation commands (sh blocks) are not run; every r block is an example.

test_that("the examples of the R page run in order", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  lines <- readLines(page, warn = FALSE)
  open <- grep("^```r\\s*$", lines)
  close <- which(lines == "```")
  expect_true(length(open) > 0L, info = "no r example block in r/README.md")
  env <- new.env(parent = globalenv())
  for (start in open) {
    end <- min(close[close > start])
    code <- lines[(start + 1L):(end - 1L)]
    for (expr in parse(text = code, keep.source = FALSE)) {
      eval(expr, envir = env)
    }
  }
  expect_true(TRUE)
})
