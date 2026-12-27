# Given the examples of the R page (r/README.md), when they run in order in one new environment,
# then every example runs without an error. The installation lines (sh) and the blocks that only
# show a call with a placeholder name (measured_number, which the user supplies) are left out.
page <- normalizePath(testthat::test_path("..", "..", "README.md"), mustWork = FALSE)

test_that("the R page is there", {
  expect_true(file.exists(page))
})

test_that("the examples of the R page run in order", {
  skip_if(!file.exists(page), "the R page is missing")
  lines <- readLines(page, warn = FALSE)
  starts <- which(lines == "```r")
  blocks <- character()
  for (s in starts) {
    end <- which(seq_along(lines) > s & lines == "```")[1]
    code <- paste(lines[(s + 1):(end - 1)], collapse = "\n")
    if (!grepl("measured_number", code, fixed = TRUE)) blocks <- c(blocks, code)
  }
  expect_gt(length(blocks), 0)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    res <- tryCatch(
      {
        capture.output(eval(parse(text = blocks[[i]]), envir = env))
        NULL
      },
      error = function(e) conditionMessage(e)
    )
    expect_null(res, label = paste("example", i))
  }
})
