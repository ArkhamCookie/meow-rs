use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const IP: &str = "127.0.0.1";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) {
	let buf_reader = BufReader::new(&stream);
	let request_line = buf_reader.lines().next().unwrap().unwrap();

	let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
		("HTTP/1.1 200 OK", "./html/default.html")
	} else {
		("HTTP/1.1 404 NOT FOUND", "./html/404.html")
	};

	let contents = fs::read_to_string(filename).unwrap();
	let length = contents.len();
	let response = format!(
		"{}\r\nContent-Length: {}\r\n\r\n{}",
		status_line,
		contents.len(),
		contents
	);

	stream.write_all(response.as_bytes()).unwrap();
}

fn main() {
	let address = format!("{}:{}", IP, PORT);
	println!("Listening on http://{}...", address);

	let listener = TcpListener::bind(address).unwrap();

	for stream in listener.incoming() {
		let stream = stream.unwrap();

		handle_connection(stream);
	}
}
