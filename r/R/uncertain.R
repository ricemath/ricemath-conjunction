# Uncertain inputs. An argument of the S3 class "uncertain" gives its nominal values and its
# standard deviations through the accessors nominal() and std_dev(); a plain number is exact.
# This file is used only after the plain path has found an argument that is not numeric.
# The C library gets the nominal values, the deviations and a correlation matrix. Each available
# result is the plain nominal value plus the sum of gradient times (input - nominal), made with the
# operators of the caller's class, so the correlations of the inputs stay in the result.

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

.enc_names <- c("xm", "zm", "sxx", "sxz", "szz")
.u_input_names <- list(
  c("sxx", "sxy", "syy"), c(.enc_names, "r"), c(.enc_names, "r"), c(.enc_names, "r"),
  c(.enc_names, "r"), c(.enc_names, "r"), c(.enc_names, "r", "k"),
  c(.enc_names, "r", "threshold"), c(.enc_names, "r"), c(.enc_names, "r"), c(.enc_names, "r"),
  c("lo", "hi"), c("centre", "half"), "x", "q", "p", c("a1", "e1", "a2", "e2"),
  c("miss", "speed", "d")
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

# Flatten one argument to a list of slots (object, nominal, std_dev), in order. A slot of a plain
# number holds the number as its object and is exact.
.slots <- function(x) {
  if (inherits(x, "uncertain")) {
    v <- .accessor("nominal", x)
    s <- .accessor("std_dev", x)
    if (length(v) != 1L || length(s) != 1L) {
      stop("an uncertain element needs a single nominal and std_dev", call. = FALSE)
    }
    return(list(list(object = x, nominal = v, std_dev = s, uncertain = TRUE)))
  }
  if (is.list(x) && !is.object(x)) return(unlist(lapply(x, .slots), recursive = FALSE))
  lapply(as.numeric(x), function(v) list(object = v, nominal = v, std_dev = 0, uncertain = FALSE))
}

# The covariance of two objects: the function covariance() of the caller when there is one, the
# variance for the same object, else zero (independent inputs).
.covariance <- function(a, b, sa, sb) {
  f <- get0("covariance", envir = globalenv(), mode = "function")
  if (!is.null(f)) return(as.numeric(f(a, b)))
  if (identical(a, b)) sa * sb else 0
}

# The correlation matrix of the slots, row-major; NULL when every pair is independent. An exact
# input (std_dev zero) has no correlation, so there is no division by zero.
.correlation <- function(slots) {
  n <- length(slots)
  m <- diag(1, n)
  linked <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) {
    a <- slots[[i]]
    b <- slots[[j]]
    if (i == j || !a$uncertain || !b$uncertain) next
    if (!isTRUE(a$std_dev > 0 && is.finite(a$std_dev))) next
    if (!isTRUE(b$std_dev > 0 && is.finite(b$std_dev))) next
    r <- .covariance(a$object, b$object, a$std_dev, b$std_dev) / (a$std_dev * b$std_dev)
    m[i, j] <- max(-1, min(1, r))
    linked <- linked || m[i, j] != 0
  }
  if (linked) as.numeric(t(m)) else NULL
}

.type_error <- function(msg) {
  stop(structure(class = c("ricemath_type_error", "error", "condition"),
                 list(message = msg, call = NULL)))
}

.near_limit <- function(msg) {
  warning(structure(class = c("ricemath_near_limit", "warning", "condition"),
                    list(message = msg, call = NULL)))
}

.uncertain_call <- function(name, args, single = FALSE) {
  fn <- match(name, .u_names)
  if (is.na(fn)) {
    .type_error(paste0(name, ": an uncertain element is not allowed in an array argument"))
  }
  slots <- unlist(lapply(args, .slots), recursive = FALSE)
  value <- vapply(slots, `[[`, numeric(1L), "nominal")
  std_dev <- vapply(slots, `[[`, numeric(1L), "std_dev")
  res <- .Call(C_call_p_c, as.integer(fn - 1L), as.numeric(value), as.numeric(std_dev),
               .correlation(slots), isTRUE(single))
  if (res$status != 0L) {
    msg <- paste0(name, ": ", res$kind, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(message = msg, call = NULL, status = res$status, field = res$field,
           kind = res$kind, reason = res$reason)
    ))
  }
  inputs <- .u_input_names[[fn]]
  n <- length(slots)
  m <- length(res$value)
  nm <- .u_result_names[[fn]]
  out <- vector("list", m)
  gone <- character()
  for (k in seq_len(m)) {
    label <- if (is.null(nm)) name else nm[[k]]
    note <- res$note[[k]]
    position <- bitwShiftR(note, 8L)
    where <- if (position >= 1L && position <= length(inputs)) inputs[[position]] else NA_character_
    if (bitwAnd(note, 255L) == 2L) {
      gone[[label]] <- if (is.na(where)) "no single linear uncertainty" else paste("input", where)
      out[k] <- list(NA)
      next
    }
    if (bitwAnd(note, 255L) == 1L) {
      .near_limit(paste0(name, ": near_limit: ", label, " is near a limit of ",
                         if (is.na(where)) "a branch quantity or an input" else where))
    }
    x <- res$value[[k]]
    for (i in seq_len(n)) {
      if (slots[[i]]$uncertain) {
        x <- x + res$gradient[[(k - 1L) * n + i]] * (slots[[i]]$object - slots[[i]]$nominal)
      }
    }
    out[[k]] <- x
  }
  if (is.null(nm)) return(out[[1L]])
  names(out) <- nm
  structure(out, class = "ricemath_measured", unavailable = gone)
}

#' @export
print.ricemath_measured <- function(x, ...) {
  gone <- attr(x, "unavailable")
  for (label in names(x)) {
    cat(label, ": ", if (label %in% names(gone)) "NA" else format(unclass(x)[[label]]), "\n", sep = "")
  }
  if (length(gone)) {
    cat("unavailable: ", paste0(names(gone), " (", gone, ")", collapse = ", "), "\n", sep = "")
  }
  invisible(x)
}
