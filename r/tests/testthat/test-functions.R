# Given each function, when called with valid input, then the result is finite and has the right length.
s1 <- c(7000000, 0, 0, 0, 7500, 0)
s2 <- c(7000100, 50, 0, 10, -7500, 0)
e <- c(100, 50, 400, 0, 900)

test_that("closest_approach returns t, miss and speed", {
  r <- closest_approach(s1, s2)
  expect_named(r, c("t", "miss", "speed"))
  expect_true(all(is.finite(r)))
  expect_equal(r[["speed"]], sqrt(sum((s1[4:6] - s2[4:6])^2)), tolerance = 1e-9)
})

test_that("single precision agrees with double to about 1e-4", {
  expect_equal(pc_foster(e, 10, single = TRUE), pc_foster(e, 10), tolerance = 1e-4)
})

test_that("normal_interval of -1 to 1 is the normal mass inside one sigma", {
  expect_equal(normal_interval(-1, 1), 0.6826894921370859, tolerance = 1e-12)
})

test_that("the version is a string and the names list has 30 entries", {
  expect_true(nzchar(ricemath_version()))
  expect_length(ricemath_function_names(), 31)
})

# Given input the C library rejects, when a function is called, then the caller gets an error
# of class ricemath_error and the process goes on.
test_that("rejected input gives a ricemath_error", {
  err <- tryCatch(pc_foster(e, -1), ricemath_error = function(x) x)
  expect_s3_class(err, "ricemath_error")
  expect_equal(err$status %% 256L, 1L)
  expect_error(normal_quantile(2), class = "ricemath_error")
  expect_error(normal_interval(NaN, 1), class = "ricemath_error")
})

test_that("wrong input length is an R error, not a crash", {
  expect_error(closest_approach(1:3, s2), "expected 12")
  expect_error(ricemath_call("nope", list()), "unknown function")
})
