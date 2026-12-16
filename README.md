# Advent of Code 2025

Solutions to the **[Advent of Code 2026](https://adventofcode.com/2026)** challenges,
using the Rust programming language.

> This document and the solutions are a work in progress,
> and may often be reviewed and reworked.

## About these solutions

Instead of atacking the problems with quick and dirty solutions,
the intention is to choose approches that are interesting to me.

This year, I intend to use Rust nightly features.

## Submission

The solutions submission are performed by test functions gated with the "submit" feature.

```
# All
cargo test --release --features submit
# One
cargo test --release --features submit day\d{2}::submit
```
