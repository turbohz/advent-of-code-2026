#![expect(unused)]

use aoc_driver::solve::*;

pub const YEAR:i32 = 2026;

mod day01;
mod day02;


use std::fmt::Display;
use itertools::{Itertools,assert_equal};

use indoc::indoc;
use aoc_driver::Part;
use peg::{error::ParseError, str::LineCol};
use std::convert::identity;
use macro_rules_attribute::apply;

trait Ok<T> {
	fn ok(self) -> anyhow::Result<T>;
}

impl<T> Ok<T> for T {
	fn ok(self) -> anyhow::Result<T> {
		anyhow::Result::Ok(self)
	}
}

/// A generic parse for multiline input
/// Takes a Rust-peg parse function that is applied to every line
fn parse<'a,T>(input: &'a str, parse:fn(&'a str) -> Result<T,ParseError<LineCol>>) -> impl Clone+DoubleEndedIterator<Item=T> + use<'a,T> {
	input.lines().map(move |l| {
		parse(l)
			.inspect_err(|e| eprintln!("Failed parsing {l}: {e}"))
			.expect("Parser should not fail")
	})
}
