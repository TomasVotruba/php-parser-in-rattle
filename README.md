# php-parser-in-rattle

A PHP parser written in [Rattle](https://github.com/anthropics/rattle), a Rust-like language whose compiler proves programs memory safe. It is a port of a small part of [php-parser-in-rust](https://github.com/rectorphp/php-parser-in-rust), and dumps the same AST.

This is an experiment. Rattle is an unmaintained research preview, so don't use this in production.

**Status:** tested with `rustc` only. It has not been compiled or proved by Rattle yet.

## What it parses

- `echo`, `return`, `if`/`elseif`/`else`, `while`, blocks, and functions with default parameter values
- variables, constants, numbers, strings without variables, and function calls
- binary operators other than `instanceof` and `|>`, all compound assignments, and unary `+`, `-` and `!`

Anything else, such as classes, arrays, types or `"$variables"` in strings, is refused with an error. Parsing stops at the first error.

## Build

Rattle has no prebuilt compiler. [Build it from source](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) in `../rattle`, which takes hours, and install [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`. Then run:

```bash
bazel build //:php_parser_in_rattle     # with proofs
bazel build //:unproved                 # without proofs, faster
bazel-bin/php_parser_in_rattle file.php
```

The sources are `.rs` files in Rattle's Rust dialect, so `cargo test` also works for a quick check. Cargo proves nothing.

## Tests

```bash
cargo test
tests/fixtures.sh bazel-bin/php_parser_in_rattle
```

The fixtures' dumps come from php-parser-in-rust.
