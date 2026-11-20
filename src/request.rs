use std::io::{BufRead, BufReader};
use std::net::TcpStream;

use crate::types::Method;

///
///
/// TODO: headers
pub(crate) struct Request {
	pub(crate) method: Method,
	pub(crate) path: String,
}

impl Request {
	pub(crate) fn new(stream: &TcpStream) -> Self {
		let buf_reader = BufReader::new(stream);

		let request_line = buf_reader
			.lines()
			.next()
			.expect("should be a request line")
			.unwrap();

		let mut parts = request_line.split_whitespace();
		let method = Method::new(parts.next().expect("should be a method"));
		let path = format!(".{}", parts.next().expect("should be a path"));

		Self { method, path }
	}
}
