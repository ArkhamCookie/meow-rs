use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};

use crate::request::Request;
use crate::threads::ThreadPool;

mod config;
mod request;
mod threads;
mod types;
mod utils;

const IP: &str = "0.0.0.0";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) -> Result<(), io::Error> {
	let request = Request::new_from_stream(&stream);
	let response = Request::fetch(&request).unwrap();

	stream.write_all(&response)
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
