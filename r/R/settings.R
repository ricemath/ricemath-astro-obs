# The settings record of the C library. R reads files and environment variables only;
# the C library parses the text. Order of the layers: defaults, file (RICEMATH_CONFIG),
# environment (RICEMATH_ASTROOBS_*), program calls, the `settings` argument of a call.

.rm_settings_call <- function(op, block, a = NULL, b = NULL) {
  res <- .Call("rmr_settings", op, block, a, b)
  if (res$status != 0L) {
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(
        message = paste0(
          if (nzchar(res$field)) paste0(res$field, ": ") else "",
          if (nzchar(res$reason)) res$reason else paste("status", res$status),
          if (!is.na(res$line)) paste0(" (line ", res$line, ")") else ""
        ),
        call = NULL, status = res$status, field = res$field, reason = res$reason,
        key = res$field, line = res$line
      )
    ))
  }
  res$value
}

.rm_with <- function(name, settings, args) {
  if (!inherits(settings, "ricemath_settings")) stop("settings must come from settings_new()")
  res <- .Call("rmr_settings_with", name, settings$block, args)
  if (res$status != 0L) {
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(
        message = paste0(if (nzchar(res$field)) paste0(res$field, ": ") else "", res$reason),
        call = NULL, status = res$status, field = res$field, reason = res$reason
      )
    ))
  }
  res$value
}

# One `key: value` line of the written text gives one named entry.
.rm_setting_lines <- function(text) {
  lines <- strsplit(text, "\n", fixed = TRUE)[[1]]
  hit <- regmatches(lines, regexec("^\\s+([A-Za-z0-9_.]+):\\s*(.*)$", lines))
  hit <- hit[lengths(hit) == 3L]
  stats::setNames(vapply(hit, `[`, "", 3L), vapply(hit, `[`, "", 2L))
}

.rm_setting_mark <- function(s, before, source) {
  was <- .rm_setting_lines(before)
  now <- .rm_setting_lines(settings_yaml(s))
  for (key in names(now)) {
    if (is.na(was[key]) || was[key] != now[[key]]) {
      s$source[[sub("_sd$", "", key)]] <- source
    }
  }
  invisible(s)
}

settings_new <- function() {
  s <- new.env(parent = emptyenv())
  s$block <- raw(.Call("rmr_settings_size"))
  s$source <- list()
  class(s) <- "ricemath_settings"
  .rm_settings_call("default", s$block)
  s
}

settings_get <- function(s, key) {
  res <- .Call("rmr_settings", "get", s$block, key, NULL)
  if (res$status == 0L) return(res$value)
  .rm_settings_call("get_named", s$block, key)
}

settings_set <- function(s, key, value, source = "program") {
  before <- settings_yaml(s)
  .rm_settings_call("set", s$block, key, as.numeric(value))
  .rm_setting_mark(s, before, source)
}

settings_set_named <- function(s, key, name, source = "program") {
  before <- settings_yaml(s)
  .rm_settings_call("set_named", s$block, key, name)
  .rm_setting_mark(s, before, source)
}

.rm_settings_apply <- function(op, s, text, source) {
  before <- settings_yaml(s)
  n <- .rm_settings_call(op, s$block, text)
  .rm_setting_mark(s, before, source)
  invisible(n)
}

settings_apply_yaml <- function(s, text, source = "program") .rm_settings_apply("apply_yaml", s, text, source)
settings_apply_env_text <- function(s, text, source = "program") .rm_settings_apply("apply_env_text", s, text, source)

settings_apply_env_var <- function(s, name, value, source = "program") {
  before <- settings_yaml(s)
  hit <- .rm_settings_call("apply_env_var", s$block, name, value)
  .rm_setting_mark(s, before, source)
  hit
}

.rm_settings_apply_file <- function(s, path) {
  text <- paste(readLines(path, warn = FALSE, encoding = "UTF-8"), collapse = "\n")
  if (grepl("(^|/)(\\.env(\\..*)?|[^/]*\\.env)$", path)) {
    settings_apply_env_text(s, text, "file")
  } else {
    settings_apply_yaml(s, text, "file")
  }
}

.rm_settings_apply_environ <- function(s, environ) {
  for (name in sort(names(environ))) {
    if (startsWith(name, "RICEMATH_ASTROOBS_")) {
      settings_apply_env_var(s, name, environ[[name]], "environment")
    }
  }
  s
}

settings_from_file <- function(path) {
  s <- settings_new()
  .rm_settings_apply_file(s, path)
  s
}

settings_from_env <- function(environ = as.list(Sys.getenv())) {
  .rm_settings_apply_environ(settings_new(), environ)
}

# Defaults, then the file named by RICEMATH_CONFIG, then the environment. No search for a file.
settings_from_process <- function() {
  s <- settings_new()
  named <- Sys.getenv("RICEMATH_CONFIG", "")
  if (nzchar(named)) .rm_settings_apply_file(s, named)
  .rm_settings_apply_environ(s, as.list(Sys.getenv()))
}

settings_yaml <- function(s) .rm_settings_call("write_yaml", s$block)
settings_fingerprint <- function(s) .rm_settings_call("fingerprint", s$block)
settings_validate <- function(s) {
  .rm_settings_call("validate", s$block)
  invisible(s)
}

settings_describe <- function(s) {
  now <- .rm_setting_lines(settings_yaml(s))
  keys <- names(now)[!grepl("_sd$", names(now))]
  out <- lapply(keys, function(k) {
    list(value = now[[k]], std_dev = if (!is.na(now[paste0(k, "_sd")])) now[[paste0(k, "_sd")]] else NULL,
         source = if (is.null(s$source[[k]])) "default" else s$source[[k]])
  })
  stats::setNames(out, keys)
}

settings_copy <- function(s) {
  other <- settings_new()
  settings_apply_yaml(other, settings_yaml(s))
  other$source <- s$source
  other
}
