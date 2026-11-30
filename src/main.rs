use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};

use crate::fetch::Fetch;
use crate::request::Request;
use crate::threads::ThreadPool;

mod fetch;
mod request;
mod threads;
mod types;

const IP: &str = "0.0.0.0";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) -> Result<(), io::Error> {
	let request = Request::new(&stream);

	let fetch = Fetch::new(request.method, request.path);
	let response = Fetch::fetch(&fetch).unwrap();

	if response.content_text.is_none() {
		if response.content_binary.is_none() {
			return stream.write_all(response.status_line.as_bytes());
		}

		return stream.write_all(response.content_binary.unwrap().as_ref());
	}

	stream.write_all(response.content_text.unwrap().as_bytes())
}

fn main() {
	let address = format!("{}:{}", IP, PORT);
	println!("Listening on http://{}...", address);

	let listener = TcpListener::bind(address).unwrap();
	let pool = ThreadPool::new(4);

	for stream in listener.incoming() {
		let stream = stream.unwrap();

		pool.execute(|| {
			let connection = handle_connection(stream);

			if connection.is_err() {
				eprintln!("[ERROR]: Issue getting data from connection");
			}
		});
	}

	println!("Shutting down...");
}
