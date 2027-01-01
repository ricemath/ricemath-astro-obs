# Runs the R examples of r/README.md in order, in one new environment.
# Each ```r block of the page is a complete example that a user can copy. The installation
# commands are in a ```sh block, and they are not run here, so they are left out by design.
# If the page is missing, or one example stops, this test fails.

# Returns the text of each ```r block of the page, in the order of the page.
readme_r_blocks <- function(path) {
  lines <- readLines(path, warn = FALSE)
  blocks <- list()
  current <- NULL
  for (line in lines) {
    if (is.null(current)) {
      if (identical(line, "```r")) current <- character(0)
    } else if (identical(line, "```")) {
      blocks[[length(blocks) + 1L]] <- paste(current, collapse = "\n")
      current <- NULL
    } else {
      current <- c(current, line)
    }
  }
  blocks
}

test_that("the R page exists and has examples", {
  path <- file.path("..", "..", "README.md")
  expect_true(file.exists(path), info = "r/README.md must exist next to r/tests")
  if (!file.exists(path)) return(invisible())
  blocks <- readme_r_blocks(path)
  expect_gt(length(blocks), 0L)
})

test_that("the examples of the R page run in order in a new environment", {
  path <- file.path("..", "..", "README.md")
  expect_true(file.exists(path), info = "r/README.md must exist next to r/tests")
  if (!file.exists(path)) return(invisible())
  blocks <- readme_r_blocks(path)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    err <- tryCatch({
      for (e in parse(text = blocks[[i]], keep.source = FALSE)) {
        utils::capture.output(eval(e, envir = env))
      }
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(err, info = paste0("example ", i, " of r/README.md stops: ", err))
  }
})

# Given the generated R page, when local links are resolved, then their targets exist.
test_that("the R page local links resolve from its own folder", {
  path <- file.path("..", "..", "README.md")
  text <- paste(readLines(path, warn = FALSE), collapse = "\n")
  links <- regmatches(text, gregexpr("\\]\\([^[:space:])]+\\)", text))[[1]]
  targets <- sub("^\\]\\(", "", sub("\\)$", "", links))
  targets <- targets[!grepl("^([[:alpha:]][[:alnum:]+.-]*:|#|/)", targets)]
  targets <- unique(sub("#.*$", "", targets))
  expect_gt(length(targets), 0L)
  for (target in targets) {
    expect_true(file.exists(file.path(dirname(path), target)), info = target)
  }
})
