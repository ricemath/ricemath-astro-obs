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
