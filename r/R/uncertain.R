# Uncertain inputs. An argument of the S3 class "uncertain" gives its nominal values and its
# standard deviations through the accessors nominal() and std_dev(); a plain number is exact.
# This file is used only after the plain path has found an argument that is not numeric.

.u_names <- c(
  "principal_2d", "pc_small_radius", "pc_max_small_radius", "pc_orientation_bounds",
  "pc_max_major_axis", "pc_max_orientation_scale", "pc_small_radius_scaled",
  "pc_dilution_scales", "pc_chan", "pc_foster", "pc_equal_area_square", "normal_interval",
  "normal_centred", "normal_upper_tail", "normal_upper_quantile", "normal_quantile",
  "apsis_gap", "encounter_duration"
)

.u_result_names <- list(
  c("var_major", "var_minor", "angle"), NULL, c("pc", "k"), c("lo", "hi"), c("pc", "k"),
  c("pc", "k"), NULL, c("lo", "hi"), NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL
)

# TRUE for an uncertain object, or for a plain list that holds one.
.is_uncertain <- function(x) {
  if (inherits(x, "uncertain")) return(TRUE)
  is.list(x) && !is.object(x) && any(vapply(x, .is_uncertain, logical(1L)))
}

# An accessor of the class: the generic of the package that defines the class when it is on the
# search path, else the list field of the same name.
.accessor <- function(field, x) {
  f <- get0(field, envir = globalenv(), mode = "function")
  v <- if (is.null(f)) unclass(x)[[field]] else f(x)
  if (is.null(v)) stop("an uncertain object needs the accessor ", field, "()", call. = FALSE)
  as.numeric(v)
}

# Flatten one argument to its nominal values and standard deviations, in order.
.flatten_uncertain <- function(x) {
  if (inherits(x, "uncertain")) {
    v <- .accessor("nominal", x)
    s <- .accessor("std_dev", x)
    if (length(v) != length(s)) stop("nominal and std_dev differ in length", call. = FALSE)
    return(list(value = v, std_dev = s))
  }
  if (is.list(x) && !is.object(x)) {
    parts <- lapply(x, .flatten_uncertain)
    return(list(value = unlist(lapply(parts, `[[`, "value")),
                std_dev = unlist(lapply(parts, `[[`, "std_dev"))))
  }
  v <- as.numeric(x)
  list(value = v, std_dev = numeric(length(v)))
}

.type_error <- function(msg) {
  stop(structure(class = c("ricemath_type_error", "error", "condition"),
                 list(message = msg, call = NULL)))
}

.uncertain_call <- function(name, args, single = FALSE) {
  fn <- match(name, .u_names)
  if (is.na(fn)) {
    .type_error(paste0(name, ": an uncertain element is not allowed in an array argument"))
  }
  parts <- lapply(args, .flatten_uncertain)
  value <- unlist(lapply(parts, `[[`, "value"))
  std_dev <- unlist(lapply(parts, `[[`, "std_dev"))
  res <- .Call(C_call_u_c, as.integer(fn - 1L), as.numeric(value), as.numeric(std_dev), isTRUE(single))
  if (res$status != 0L) {
    msg <- paste0(name, ": ", res$kind, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(message = msg, call = NULL, status = res$status, field = res$field,
           kind = res$kind, reason = res$reason)
    ))
  }
  m <- matrix(res$values, nrow = 3L)
  nm <- .u_result_names[[fn]]
  out <- list(value = m[1L, ], std_dev = m[2L, ], note = as.integer(m[3L, ]))
  if (!is.null(nm)) out <- lapply(out, function(v) { names(v) <- nm; v })
  structure(out, class = "ricemath_measured")
}
