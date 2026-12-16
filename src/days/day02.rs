// https://adventofcode.com/2026/day/2

use std::{ascii::Char, io::SeekFrom::Current, str::Chars};

use anyhow::Context;
use num::Integer;
use num_enum::{TryFromPrimitive};

use super::*;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(derive_more::Display)]
#[derive(TryFromPrimitive)]
enum WaypointColor {
	Red    = b'r',
	Orange = b'o',
	Yellow = b'y',
	Green  = b'g',
	Blue   = b'b',
	Violet = b'v',
}

impl TryFrom<char> for WaypointColor {
	type Error = anyhow::Error;

	fn try_from(value: char) -> Result<Self, Self::Error> {

		let c = value.as_ascii()
			.context("Invalid char: '{value}: Nont an ASCII char")?;

		WaypointColor::try_from_primitive(c.to_u8())
			.context("Invalid char '{value}': Not a WaypointColor variant")
	}
}

struct WaypointIter {
	cursor: usize,
	elements: Vec<WaypointColor>
}

impl WaypointIter {
	// _Shadows_ the Iterator::next() method,
	// to always return a `WaipointColor`
	pub fn next(&mut self) -> WaypointColor {
		<Self as Iterator>::next(self).unwrap()
	}

	pub fn cycle_len(&self) -> usize {
		self.elements.len()
	}
}

impl Iterator for WaypointIter {
	type Item = WaypointColor;

	fn next(&mut self) -> Option<Self::Item> {
		let next = self.elements[self.cursor];
		self.cursor = (self.cursor + 1) % self.elements.len();
		return Some(next)
	}
}

impl<'a> TryFrom<Chars<'a>> for WaypointIter {
	type Error = anyhow::Error;

	fn try_from(chars: Chars) -> Result<Self, Self::Error> {

		let elements = chars.map(|c| WaypointColor::try_from(c)).try_collect()
			.context("Invalid value in program")?;

		Ok(WaypointIter { cursor: 0, elements })
	}
}

#[cfg_attr(feature = "submit", apply(submit))]
struct Part1;

impl Solution for Part1 {

	const YEAR: i32 = YEAR;
	const DAY: i32 = 02;
	const PART: Part = Part::Part1;

	fn solve(input:&str) -> anyhow::Result<impl Display> {

		let mut waypoints:WaypointIter = "roygbv".chars().try_into()?;
		let mut program = input.chars().map(|c|
			WaypointColor::try_from(c)
				.expect("Input should be a valid color sequence")
		);

		// initialize cursor at the first element
		let mut current:WaypointColor = waypoints.next();
		let mut distance = 0;
		let max_len = waypoints.cycle_len();

		'outer: while let Some(target) = program.next() {

			for i in 1..=max_len {
				current = waypoints.next();
				if current == target {
					distance += i;
					continue 'outer;
				}
			}

			unreachable!("BUG!")

		}

		Ok(distance)
	}
}

#[cfg(test)]
mod test {

	use super::*;

	use std::assert_matches;
	use rstest::rstest;

	#[rstest]
	// each of 'roygbv' is a valid waypoint color
	#[case("r",Some(WaypointColor::Red   ))]
	#[case("o",Some(WaypointColor::Orange))]
	#[case("y",Some(WaypointColor::Yellow))]
	#[case("g",Some(WaypointColor::Green ))]
	#[case("b",Some(WaypointColor::Blue  ))]
	#[case("v",Some(WaypointColor::Violet))]
	// 'k' is not
	#[case("k",None)]
	fn test_waypoint(#[case] input:char, #[case] expected:Option<WaypointColor>) {

		assert_matches!(WaypointColor::try_from(input).ok(),expected);
	}

	#[rstest]
	#[case("obbvb" , 16)]
	#[case("roygbv", 11)]
	#[case("vbgyor", 30)]
	#[case("vvvvvv", 35)]
	fn test_examples_part1(#[case] input:&str, #[case] expected:usize) {

		let actual = Part1::solve(input).unwrap().to_string().parse::<usize>().unwrap();
		assert_eq!(actual,expected)
	}
}
