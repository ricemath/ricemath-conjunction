# Given the results of the C library for every fixture case (one line per case), when each case
# is called from R, then status, field and every result bit agree.
path <- Sys.getenv("RICEMATH_CONJUNCTION_RESULTS")
skip_if(!nzchar(path), "RICEMATH_CONJUNCTION_RESULTS is not set")

hex_double <- function(h) {
  from <- seq(1, 15, 2)
  readBin(as.raw(strtoi(substring(h, from, from + 1), 16L)), "double", endian = "big")
}
one_bits <- function(v) paste(sprintf("%02x", as.integer(writeBin(v, raw(), endian = "big"))), collapse = "")
bits <- function(x) paste(vapply(x, one_bits, ""), collapse = " ")

test_that("every replay line agrees with the C result", {
  lines <- readLines(path)
  end <- grep("^END ", lines, value = TRUE)
  expect_length(end, 1)
  rows <- grep("^R\t", lines, value = TRUE)
  expect_equal(length(rows), as.integer(sub("END ", "", end)))
  # Functions that this package does not offer yet (the 3D miss distance) are not replayed.
  rows <- rows[as.integer(vapply(strsplit(rows, "\t", fixed = TRUE), `[`, "", 3)) <= 30L]
  seen <- character()
  bad <- 0L
  for (ln in rows) {
    f <- strsplit(ln, "\t", fixed = TRUE)[[1]]
    f <- c(f, rep("", 8 - length(f)))
    fn <- as.integer(f[3])
    args <- if (nzchar(f[5])) vapply(strsplit(f[5], " ", fixed = TRUE)[[1]], hex_double, 0) else numeric()
    res <- ricemathconjunction:::ricemath_raw(fn, args, f[2] == "f32")
    field <- if (f[8] == "-") "" else f[8]
    same <- identical(as.integer(res$status), as.integer(f[7])) && identical(res$field, field) &&
      identical(bits(res$values), f[6])
    if (!same) bad <- bad + 1L
    seen <- c(seen, paste(f[2], fn))
  }
  expect_equal(bad, 0L)
  expect_equal(length(unique(seen)), 62L)
})

test_that("public Monte Carlo preserves named errors and exact counts", {
  for (single in c(FALSE, TRUE)) {
    out <- pc_monte_carlo(c(0, 0, 0, 0, 1, 0), rep(0, 36), 1, rep(0, 12), 0.05, single)
    expect_equal(unname(out[c("hits", "samples", "pc")]), c(2, 2, 1))
    err <- tryCatch(pc_monte_carlo(c(0, 0, 0, 0, 1, 0), rep(0, 36), 1, numeric(), 0.05, single),
      ricemath_error = function(x) x)
    expect_equal(err$field, "normals")
  }
})
