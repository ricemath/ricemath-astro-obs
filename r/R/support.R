# Calls one C wrapper. A nonzero status becomes an R error of class ricemath_error;
# the process goes on. status, field and reason are kept on the condition.
.rm_call <- function(symbol, args, fit) {
  res <- do.call(.Call, c(list(symbol), args))
  if (res$status != 0L) {
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(
        message = paste0(
          if (nzchar(res$field)) paste0(res$field, ": ") else "",
          if (nzchar(res$reason)) res$reason else paste("status", res$status)
        ),
        call = NULL, status = res$status, field = res$field, reason = res$reason
      )
    ))
  }
  if (fit) stats::setNames(res$values, c("slope", "intercept")) else res$values
}

# ---- Uncertain S3 inputs ----
# An uncertain object has the class name "uncertain" and is read through the caller's accessor
# functions nominal(x) and std_dev(x); covariance(x, y) is optional. The accessors are looked up
# from the calling frame, so the package needs no Imports entry. The plain path never gets here:
# the generated wrappers call .rm_uncertain only when an argument has a class attribute.
.rm_note_near_limit <- 1L
.rm_note_unavailable <- 2L

.rm_accessor <- function(name, env) get0(name, envir = env, mode = "function")

.rm_is_measured <- function(x, env) {
  if (!inherits(x, "uncertain")) return(FALSE)
  nom <- .rm_accessor("nominal", env)
  dev <- .rm_accessor("std_dev", env)
  !is.null(nom) && !is.null(dev) && is.numeric(nom(x)) && is.numeric(dev(x))
}

.rm_condition <- function(message, class, ...) {
  structure(class = c(class, "condition"), list(message = message, call = NULL, ...))
}

# Printable text of a note: kind + 256 * (input position + 1).
.rm_note_reason <- function(note, names) {
  kind <- bitwAnd(note, 255L)
  pos <- bitwShiftR(note, 8L)
  word <- switch(as.character(kind), "1" = "near a limit", "2" = "unavailable", "unknown")
  where <- if (pos >= 1L && pos <= length(names)) names[[pos]] else "?"
  list(text = paste0(word, ": input ", where), input = where)
}

# Row-major correlation of all inputs from covariance(x, y) of the measured ones, or NULL.
.rm_correlation <- function(args, measured, devs, env) {
  cov <- .rm_accessor("covariance", env)
  n <- length(args)
  if (is.null(cov)) return(NULL)
  m <- diag(n)
  found <- FALSE
  idx <- which(measured)
  for (i in idx) for (j in idx) {
    if (i == j) next
    c_ij <- cov(args[[i]], args[[j]])
    if (!is.numeric(c_ij) || length(c_ij) != 1L || is.na(c_ij) || c_ij == 0) next
    scale <- devs[[i]] * devs[[j]]
    if (scale > 0) {
      m[i, j] <- c_ij / scale
      found <- TRUE
    }
  }
  if (found) as.vector(t(m)) else NULL
}

.rm_uncertain <- function(name, names, args, single, env, plain) {
  measured <- vapply(args, .rm_is_measured, logical(1L), env = env)
  if (isTRUE(single) || !any(measured)) return(plain())
  plainok <- vapply(args, function(a) is.numeric(a) && length(a) == 1L, logical(1L))
  if (!all(plainok | measured)) return(plain())
  nom <- .rm_accessor("nominal", env)
  dev <- .rm_accessor("std_dev", env)
  pick <- function(i, f, other) as.numeric(if (measured[[i]]) f(args[[i]]) else other)
  values <- vapply(seq_along(args), function(i) pick(i, nom, args[[i]]), numeric(1L))
  devs <- vapply(seq_along(args), function(i) pick(i, dev, 0), numeric(1L))
  corr <- .rm_correlation(args, measured, devs, env)
  res <- .Call(paste0("rmr_", name, "_propagate"), values, devs, corr)
  res$corr <- corr
  .rm_finish(res, name, names, args, values, measured, env)
}

# Turns the answer of a _propagate call into an error, a warning or the result. Tests call it
# with a canned answer.
.rm_finish <- function(res, name, names, args, values, measured, env) {
  if (res$status != 0L) {
    stop(.rm_condition(
      paste0(
        if (nzchar(res$field)) paste0(res$field, ": ") else "",
        if (nzchar(res$reason)) res$reason else paste("status", res$status)
      ),
      c("ricemath_error", "error"),
      status = res$status, field = res$field, reason = res$reason
    ))
  }
  kind <- bitwAnd(res$note, 255L)
  if (kind == .rm_note_unavailable) {
    why <- .rm_note_reason(res$note, names)
    reasons <- list(value = why$text)
    stop(.rm_condition(
      paste0(name, ": result unavailable (value = ", why$text, ")"),
      c("ricemath_no_value", "ricemath_error", "error"),
      status = 0L, field = "value", reason = why$text, input = why$input, reasons = reasons
    ))
  }
  if (kind == .rm_note_near_limit) {
    why <- .rm_note_reason(res$note, names)
    warning(.rm_condition(
      paste0(name, ": ", why$text),
      c("near_limit", "ricemath_warning", "warning"),
      input = why$input
    ))
  }
  # The caller's S3 operators build the field: value + sum(g[i] * (x[i] - nominal[i])).
  build <- function(value, grad, args, noms, idx) {
    r <- value
    for (i in idx) r <- r + grad[[i]] * (args[[i]] - noms[[i]])
    r
  }
  environment(build) <- env
  build(res$value, res$grad, args, values, which(measured))
}

# Array and batch functions take plain numbers only.
.rm_reject_batch <- function(name, names, args) {
  env <- parent.frame(2L)
  for (k in seq_along(args)) {
    a <- args[[k]]
    hit <- 0L
    if (.rm_is_measured(a, env)) {
      hit <- 1L
    } else if (is.list(a)) {
      for (i in seq_along(a)) if (.rm_is_measured(a[[i]], env)) {
        hit <- i
        break
      }
    }
    if (hit > 0L) {
      stop(.rm_condition(
        paste0(
          name, ": argument ", names[[k]], " (element ", hit, ") is an uncertain number; ",
          "array and batch arguments accept plain numbers only"
        ),
        c("ricemath_type_error", "error"), input = names[[k]]
      ))
    }
  }
  invisible(NULL)
}
