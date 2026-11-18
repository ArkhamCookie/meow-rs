use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

use crate::threads::ThreadPool;

mod threads;

const IP: &str = "127.0.0.1";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) {
	let buf_reader = BufReader::new(&stream);
	let request_line = buf_reader.lines().next().unwrap().unwrap();

	let mut parts = request_line.split_whitespace();
	let method = parts.next().unwrap();
	let path = parts.next().unwrap();

	let response = match (method, path) {
		("GET", "/") => {
			let contents = fs::read_to_string("./web/html/default.html")
				.expect("should be able to find and read default page");
			let status_line = "HTTP/1.1 200 OK";

			format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",
				status_line,
				contents.len(),
				contents,
			)
		}
		("GET", "/version") => {
			let version = env!("CARGO_PKG_VERSION");
			let contents = format!("v{}", version);
			let status_line = "HTTP/1.1 200 OK";

			format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",
				status_line,
				contents.len(),
				contents
			)
		}
		("GET", path) => {
			let path = format!(".{}", &path);

			let contents = fs::read_to_string(&path);
			let mut status_line = "HTTP/1.1 200 OK";

			let contents = match contents {
				Ok(contents) => contents,
				Err(error) => {
					eprintln!("[ERROR]: Issue getting {} file", &path);
					eprintln!("[ERROR]: {}", error);
					status_line = "500 INTERAL SERVER ERROR";
					fs::read_to_string("./web/html/500.html")
						.expect("should be able to find and read default error (500) page")
				}
			};

			let file_type = if path.ends_with(".css") {
				"text/css"
			} else if path.ends_with(".js") {
				"application/javascript"
			} else {
				"text/html"
			};

			format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
				status_line,
				file_type,
				contents.len(),
				contents
			)
		}
		_ => {
			let contents = fs::read_to_string("./web/html/404.html")
				.expect("file should be find and read default 404 page");
			let status_line = "HTTP/1.1 404 NOT FOUND";

			format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",
				status_line,
				contents.len(),
				contents
			)
		}
	};

	stream.write_all(response.as_bytes()).unwrap();
}

fn main() {
	let address = format!("{}:{}", IP, PORT);
	println!("Listening on http://{}...", address);

	let listener = TcpListener::bind(address).unwrap();
	let pool = ThreadPool::new(4);

	for stream in listener.incoming() {
		let stream = stream.unwrap();

		pool.execute(|| {
			handle_connection(stream);
		});
	}

	println!("Shutting down...");
}
