# Given objects of the S3 class uncertain, when a function is called, then the C library gets the
# nominal values, the deviations and a correlation matrix, and each result is built with the
# operators of the class, so shared sources stay correlated.
# The offline test class holds the nominal value and the derivatives with respect to unit sources.
.next_source <- local({ n <- 0L; function() { n <<- n + 1L; n } })
nominal <- function(x) UseMethod("nominal")
nominal.uncertain <- function(x) unclass(x)$nominal
std_dev <- function(x) UseMethod("std_dev")
std_dev.uncertain <- function(x) {
  d <- unclass(x)$derivs
  if (any(is.na(d)) || any(d < 0)) return(d[[1L]])  # a bad deviation reaches the C library
  sqrt(sum(d^2))
}
covariance <- function(a, b) {
  da <- unclass(a)$derivs
  db <- unclass(b)$derivs
  keys <- intersect(names(da), names(db))
  sum(da[keys] * db[keys])
}
# The package finds the accessors and covariance() on the search path of the global environment.
for (f in c("nominal", "std_dev", "covariance", "nominal.uncertain", "std_dev.uncertain")) assign(f, get(f), envir = globalenv())
new_u <- function(n, d) {
  sd <- if (any(is.na(d)) || any(d < 0) || any(is.infinite(d))) d[[1L]] else sqrt(sum(d^2))
  structure(list(nominal = n, std_dev = sd, derivs = d), class = "uncertain")
}
u <- function(n, s) new_u(n, setNames(s, as.character(.next_source())))
linked <- function(n, s) {
  key <- as.character(.next_source())
  Map(function(a, b) new_u(a, setNames(b, key)), n, s)
}
Ops.uncertain <- function(e1, e2) {
  num <- function(x) if (inherits(x, "uncertain")) unclass(x)$nominal else x
  der <- function(x) if (inherits(x, "uncertain")) unclass(x)$derivs else numeric()
  comb <- function(a, b, sign) {
    keys <- union(names(a), names(b))
    out <- setNames(numeric(length(keys)), keys)
    out[names(a)] <- a
    out[names(b)] <- out[names(b)] + sign * b
    out
  }
  switch(.Generic,
    "+" = new_u(num(e1) + num(e2), comb(der(e1), der(e2), 1)),
    "-" = new_u(num(e1) - num(e2), comb(der(e1), der(e2), -1)),
    "*" = if (inherits(e1, "uncertain")) {
      new_u(num(e1) * e2, der(e1) * e2)
    } else {
      new_u(e1 * num(e2), e1 * der(e2))
    },
    stop("unsupported operator"))
}
e <- c(100, 50, 400, 0, 900)
# The operators of the class are found the same way, from the package code.
assign("Ops.uncertain", Ops.uncertain, envir = globalenv())
dev <- function(x) sqrt(sum(unclass(x)$derivs^2))

test_that("a plain call returns the plain numeric result", {
  expect_type(pc_foster(e, 10), "double")
  expect_false(inherits(pc_foster(e, 10), "ricemath_measured"))
})

test_that("an exact uncertain value gives the plain bits and no spread", {
  r <- normal_interval(u(-1, 0), 1)
  expect_equal(nominal(r), normal_interval(-1, 1), tolerance = 0)
  expect_equal(dev(r), 0)
})

test_that("each position keeps its order", {
  a <- normal_interval(u(-1, 0.1), 1)
  b <- normal_interval(-1, u(1, 0.1))
  expect_gt(dev(a), 0)
  expect_gt(dev(b), 0)
})

test_that("an uncertain encounter field and a radius work", {
  r <- pc_foster(list(u(100, 1), 50, 400, 0, 900), 10)
  expect_gt(dev(r), 0)
  expect_named(pc_orientation_bounds(list(u(100, 1), 50, 400, 0, 900), 10), c("lo", "hi"))
})

test_that("linked inputs agree with the reference deviation", {
  v <- linked(c(-1, 2), c(0.001, 0.002))
  r <- normal_interval(v[[1]], v[[2]])
  expect_equal(dev(r), 0.000133988791492767, tolerance = 1e-9)
  expect_equal(nominal(r), 0.8185946141203637, tolerance = 1e-9)
})

test_that("one object in two calls keeps its correlation", {
  x <- u(0.3, 0.01)
  d <- normal_quantile(x) - normal_quantile(x)
  expect_equal(dev(d), 0)
})

test_that("an input near its limit gives a named condition", {
  expect_warning(r <- normal_quantile(u(0.999, 0.001)), class = "ricemath_near_limit")
  expect_gt(dev(r), 0)
})

test_that("an out-of-range nominal keeps the error class and the name", {
  err <- tryCatch(normal_quantile(u(1.5, 0.1)), ricemath_error = function(x) x)
  expect_s3_class(err, "ricemath_error")
  expect_match(err$field, "p")
})

test_that("a jump isolates the unavailable field and a jump on all fields fails", {
  r <- suppressWarnings(principal_2d(u(4, 0.01), 0, 4.0001))
  expect_true(is.na(r$angle))
  expect_equal(names(attr(r, "unavailable")), "angle")
  expect_output(print(r), "unavailable")
  err <- tryCatch(principal_2d(u(4, 0.01), 0, 4), ricemath_error = function(x) x)
  expect_s3_class(err, "ricemath_error")
  expect_match(err$kind, "unavailable")
})

test_that("an invalid std_dev names std_dev", {
  for (bad in c(-1, Inf, NaN)) {
    err <- tryCatch(normal_quantile(new_u(0.3, c(s = bad))), ricemath_error = function(x) x)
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
