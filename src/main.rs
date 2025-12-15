/*
	takecol: Because I can't remember the syntax for 'awk'.
	A tool to split lines on whitespace and return the n-th.
*/
use std::env;
use std::io;
use std::io::BufRead;

const USAGE: &str = r#"Usage: takecol colnum [delimiter] --ignore-empty --smart
colnum: Which column should be parsed from the standard input stream, one-indexed?  If negative, begins counting from the end.
Examples:
	echo "foo bar bez" | takecol 1  # Prints "foo"
	echo "foo bar bez" | takecol -1  # Prints "bez"
	echo "foo bar bez" | takecol 2  # Prints "bar"

delimiter: (Optional)  If unspecified (default), splits on any whitespace.  If specified, uses the passed text to split the input lines.
If both delimiter and --smart are passed, the program will panic.
Examples:
	echo "a b c" | takecol 2  # Prints 'b'
	echo "a-b-c" | takecol 2 "-"  # Prints 'b'
	echo "a-b-c" | takecol 1  # Prints 'a-b-c'

--ignore-empty: Defaults: false. If specified, will not count an empty column for the purpose of indexing.
Examples:
	echo "a  b  c" | takecol 2  # Prints ' ' because there are two spaces between 'a' and 'b', thus the second 'column' is empty.
	echo "a  b  c" | takecol 2 --ignore-empty  # Prints 'b'.

--smart: Default: false.  If specified, will read from STDIN until end-of-file is reached, then attempt to determine the delimiter automatically.
Examples:
	""""
	hey     this   multiline has varying
	spaces  but    they are  slightly
	aligned on     at least  a few columns
	""" | takecol -1 --smart
	Prints: "has varying", "slightly", and "a few columns".
"#;

struct Args {
	col_num: ColNum, // The one-indexed (first item is 1, not 0) offset.  If negative, we take the n-th from the end.  -1 would be the last, -2 is second from last, etc.
	delimiter: Option<String>, // If unspecified (default), splits on any whitespace.  Otherwise, is used as the line delimiter.
	ignore_empty_columns: bool, // If true, we don't count empty splits as part of the column.
	smart_columns: bool, // If true, we read until EOF, then determine which characters are whitespace and use that as the columns. If false, uses delimiter/whitespace and tries to infer columns.
}

enum ColNum {
	FromStart(u32),
	FromEnd(u32),
}

fn main() -> io::Result<()> {
	let args = if let Some(args) = parse_args_or_print_usage() {
		args
	} else {
		return Ok(());
	};

	if args.smart_columns {
		block_split(&args);
	} else {
		streaming_split(&args);
	}
	Ok(())
}

// Argument Parsing and Help:

fn parse_args_or_print_usage() -> Option<Args> {
	if env::args().len() < 2 {
		//let progname = env::args().nth(0).unwrap_or("this".to_owned());
		println!("{}", USAGE);
		//println!("Usage: {} colnum [delim] --ignore-empty\ncolnum is 1-indexed, so for the line 'a b c', a is 1. colnum can be negative and takes from the last end: for 'a b c' -1 would be 'c'.\ndelim is a delimiter of choice, but defaults to any whitespace.\n--ignore-empty will discard empty columns. For the string 'a  c', 'c' is item 2 if empty columns are ignored.", env::args().nth(0).unwrap_or("this".to_owned()));
		return None;
	}
	let colnum = if let Ok(c) = env::args().nth(1).unwrap().parse::<i32>() {
		if c >= 0 {
			ColNum::FromStart(c as u32)
		} else {
			ColNum::FromEnd((-c) as u32)
		}
	} else {
		panic!("Failed to parse column number.");
	};
	let delimiter = env::args().nth(2);
	Some(
		Args {
			col_num: colnum,
			delimiter: delimiter,
			ignore_empty_columns: env::args().any(|a| { a.eq_ignore_ascii_case("--ignore-empty")}),
			smart_columns: false,
		}
	)
}

// Streaming Splits:

fn streaming_split(args: &Args) {
	//let mut buffer = String::new();
	//io::stdin().read_line(&mut buffer)?;
	for line in io::stdin().lock().lines() {
		if let Ok(txt) = line {
			handle_line(args, &txt);
		}
	}
}

fn split_line<'a>(args: &Args, line: &'a String) -> Vec<&'a str> {
	// TODO: Do this without a copy or allocation.
	let mut out = vec![];
	if let Some(del) = &args.delimiter {
		for w in line.split(del) {
			out.push(w);
		}
	} else {
		for w in line.split_whitespace() {
			out.push(w);
		}
	}
	out
}

fn handle_line(args: &Args, line: &String) {
	let tokens = split_line(args, line);
	let target_idx = match args.col_num {
		ColNum::FromStart(offset) => {
			offset.saturating_sub(1) // A reminder: we're one-indexed.
		},
		ColNum::FromEnd(offset) => {
			// If this is less than zero, bail out to match the behavior of the 'FromStart' case: empty.
			if offset as usize > tokens.len() { return; }
			(tokens.len() as u32).saturating_sub(offset)
		},
	};
	let mut nonempty_columns = 0;
	for v in tokens {
		if v.is_empty() && args.ignore_empty_columns {
			continue;
		} else {
			if nonempty_columns == target_idx {
				println!("{}", &v);
				return;
			}
			nonempty_columns += 1;
		}
	}
}

// Block Processing and Automatic Columns:

fn block_split(args: &Args) {
	todo!()
}


#[cfg(test)]
mod tests {
	use super::*;
}

