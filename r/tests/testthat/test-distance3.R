# Given the reference rows of tests/data, when each distance function is called, then the result is inside the Rust bound.
data_dir <- normalizePath(testthat::test_path("..", "..", "..", "tests", "data"), mustWork = FALSE)

check_file <- function(file, single, eps, tiny) {
  lines <- readLines(file.path(data_dir, file))
  seen <- 0
  for (line in lines[!startsWith(lines, "#")]) {
    cells <- strsplit(line, "\t", fixed = TRUE)[[1]]
    name <- cells[1]
    if (!(name %in% c("mahalanobis_3d", "mahalanobis_3d_tail"))) next
    f <- get(name)
    for (cell in cells[-1]) {
      parts <- strsplit(cell, "|", fixed = TRUE)[[1]]
      a <- as.numeric(strsplit(parts[1], " ", fixed = TRUE)[[1]])
      res <- strsplit(trimws(parts[2]), " ", fixed = TRUE)[[1]]
      call <- function() {
        if (name == "mahalanobis_3d_tail") f(a[1], single = single)
        else f(a[1:3], a[4:6], a[7:12], a[13:18], single = single)
      }
      seen <- seen + 1
      if (res[1] != "-") {
        expect_error(call(), class = "ricemath_error")
        next
      }
      want <- as.numeric(res[2])
      bound <- 64 * eps * as.numeric(res[3]) * abs(want) + tiny
      expect_lte(abs(unname(call()) - want), bound)
    }
  }
  expect_gte(seen, 50)
}

test_that("distance functions match the double reference rows", {
  check_file("distance3.tsv", FALSE, 2^-52, 2^-1022)
})

test_that("distance functions match the single reference rows", {
  check_file("distance3_f32.tsv", TRUE, 2^-23, 2^-126)
})

test_that("a negative d is rejected and the tail at 2 is exact to 1e-14", {
  expect_error(mahalanobis_3d_tail(-1), class = "ricemath_error")
  expect_lt(abs(mahalanobis_3d_tail(2) - 0.261464129949111), 1e-14)
})
