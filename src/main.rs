use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

use crate::handlers::Request;
use crate::threads::ThreadPool;
use crate::types::Method;

mod handlers;
mod threads;
mod types;

const IP: &str = "0.0.0.0";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) {
	let buf_reader = BufReader::new(&stream);
	let request_line = buf_reader.lines().next().unwrap().unwrap();

	let mut parts = request_line.split_whitespace();
	let method = Method::new(parts.next().unwrap());
	let path = format!(".{}", parts.next().unwrap());

	let request = Request::new(method, path);
	let response = Request::fetch(request).unwrap();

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
