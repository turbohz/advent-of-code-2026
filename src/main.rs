use std::process::ExitCode;
use aoc_driver::aoc_magic;

pub use std::convert::identity;

#[allow(unused)]
#[derive(Debug)]
pub enum AppError {
	BadConfiguration(String),
	IncorrectSolution(String)
}

pub fn cookie() -> Result<String,AppError> {
	std::env::var("COOKIE")
		.map_err(|e| {
			let msg = format!("Cookie error! {e:?}");
			AppError::BadConfiguration(msg)
		})
}

fn main() -> ExitCode {

	eprintln!("Run `cargo test --release --features submit` to build and submit solutions");

	ExitCode::FAILURE
}
