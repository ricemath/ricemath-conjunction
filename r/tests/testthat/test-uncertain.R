# Given objects of the S3 class uncertain, when a function is called, then nominal values and
# standard deviations go to the C library in argument order, and plain numbers are exact.
nominal <- function(x) UseMethod("nominal")
nominal.uncertain <- function(x) unclass(x)$nominal
std_dev <- function(x) UseMethod("std_dev")
std_dev.uncertain <- function(x) unclass(x)$std_dev
u <- function(n, s) structure(list(nominal = n, std_dev = s), class = "uncertain")
e <- c(100, 50, 400, 0, 900)

test_that("a plain call returns the plain numeric result", {
  expect_type(pc_foster(e, 10), "double")
  expect_false(inherits(pc_foster(e, 10), "ricemath_measured"))
})

test_that("an exact uncertain value gives the plain result and no spread", {
  r <- normal_interval(u(-1, 0), 1)
  expect_s3_class(r, "ricemath_measured")
  expect_equal(r$value[[1]], normal_interval(-1, 1), tolerance = 0)
  expect_equal(r$std_dev[[1]], 0)
})

test_that("each position keeps its order", {
  a <- normal_interval(u(-1, 0.1), 1)
  b <- normal_interval(-1, u(1, 0.1))
  expect_gt(a$std_dev[[1]], 0)
  expect_gt(b$std_dev[[1]], 0)
  expect_equal(normal_interval(u(-1, 0.1), u(1, 0.1))$value[[1]], a$value[[1]])
})

test_that("an uncertain encounter field and a radius work", {
  r <- pc_foster(list(u(100, 1), 50, 400, 0, 900), 10)
  expect_gt(r$std_dev[[1]], 0)
  expect_named(pc_orientation_bounds(list(u(100, 1), 50, 400, 0, 900), 10)$value, c("lo", "hi"))
})

test_that("an invalid std_dev names std_dev", {
  for (bad in c(-1, Inf, NaN)) {
    err <- tryCatch(normal_quantile(u(0.3, bad)), ricemath_error = function(x) x)
    expect_s3_class(err, "ricemath_error")
    expect_match(err$field, "std_dev")
  }
})

test_that("an uncertain element in a batch array is a type error", {
  expect_error(
    pc_monte_carlo(c(7e6, 0, 0, 0, 7500, 0), rep(1, 36), 1, list(u(0, 1), 0, 0, 0, 0, 0), 0.05),
    class = "ricemath_type_error"
  )
})
