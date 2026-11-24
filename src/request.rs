use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;

use crate::types::Method;

///
///
/// TODO: headers
pub(crate) struct Request {
	pub(crate) headers: HashMap<String, String>,
	pub(crate) method: Method,
	pub(crate) options: Vec<String>,
	pub(crate) path: String,
}

impl Request {
	pub(crate) fn new(stream: &TcpStream) -> Self {
		let mut buf_reader = BufReader::new(stream);
		let mut first_line = String::new();
		let _ = buf_reader.read_line(&mut first_line);

		let request_line = first_line
			.lines()
			.next()
			.expect("should be a request line");

		let mut request_parts = request_line.split_whitespace();
		let method = Method::new(request_parts.next().expect("should be a method"));
		let mut path_and_options: Vec<&str> = request_parts
			.next()
			.expect("should have a path (and maybe options)")
			.split('?')
			.collect();
		let path = format!(".{}", path_and_options[0]);
		let mut options = Vec::new();

		if path_and_options.len() > 1 {
			path_and_options.remove(0);

			for option in path_and_options {
				options.push(option.to_string());
			}
		}

		let mut lines = Vec::new();
		loop {
			let mut line = String::new();
			let _ = buf_reader.read_line(&mut line);

			if line == "\r\n" {
				break;
			}

			lines.push(line);
		}

		let mut headers = HashMap::new();

		for line in lines {
			if let Some((key, value)) = line.split_once(": ") {
				let clean_value = value.replace("\r\n", "");
				headers.insert(key.to_string(), clean_value);
			}
		}

		Self {
			headers,
			method,
			path,
			options,
		}
	}
}
