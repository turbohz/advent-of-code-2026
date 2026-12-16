// https://adventofcode.com/2026/day/1

use super::*;

peg::parser! {
	grammar parser() for str {

		rule digit() -> char = [c if c.is_ascii_digit()]

		pub rule id() -> u16
			= dd:$(digit()*<,3> ) {? dd.parse().or(Err("Expected two digits")) }
	}
}

#[cfg_attr(feature = "submit", apply(submit))]
struct Part1;

impl Solution for Part1 {

	const YEAR: i32 = 2026;
	const DAY: i32 = 01;
	const PART: Part = Part::Part1;

	fn solve(input:&str) -> anyhow::Result<impl Display> {

		let mut digits:Vec<_> = parse(input,parser::id).collect();

		// > Identify the 3 MOST common IDs

		digits.sort();

		let result:usize = digits.into_iter()
			.dedup_with_count()
			.k_largest_by_key(3,|item| item.0)
			.map(|item| usize::from(item.1))
			.product();

		Ok(result)
	}
}

#[cfg_attr(feature = "submit", apply(submit))]
struct Part2;

impl Solution for Part2 {

	const YEAR: i32 = 2026;
	const DAY: i32 = 01;
	const PART: Part = Part::Part2;

	fn solve(input:&str) -> anyhow::Result<impl Display> {

		let mut digits:Vec<_> = parse(input,parser::id).collect();

		// > Identify the 3 LEAST common IDs

		digits.sort();

		let result:usize = digits.into_iter()
			.dedup_with_count()
			.k_smallest_by_key(3,|item| item.0)
			.map(|item| usize::from(item.1))
			.product();

		Ok(result)

	}
}

#[cfg(test)]
mod test {

	use super::*;

	const EXAMPLE_INPUT:&str = indoc! {
	r#"
		57
		57
		55
		57
		76
		78
		57
		45
		43
		78
		43
		76
		43
		78
		57
		45
		57
		76
		43
		43
		76
	"# };

	#[test]
	fn test_parse() {
		let digits = parse(EXAMPLE_INPUT,parser::id);
		assert_eq!(digits.count(),21)
	}

	#[test]
	fn test_examples() {

		let expected = "186276";
		let actual = Part1::solve(EXAMPLE_INPUT).unwrap().to_string();

		let expected = "193050";
		let actual = Part2::solve(EXAMPLE_INPUT).unwrap().to_string();

	}
}
