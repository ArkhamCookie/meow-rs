use std::io::Write;
use std::net::{TcpListener, TcpStream};

use crate::handlers::Fetch;
use crate::request::Request;
use crate::threads::ThreadPool;

mod handlers;
mod request;
mod threads;
mod types;

const IP: &str = "0.0.0.0";
const PORT: &str = "7878";

fn handle_connection(mut stream: TcpStream) {
	let request = Request::new(&stream);

	let fetch = Fetch::new(request.method, request.path);
	let response = Fetch::fetch(fetch).unwrap();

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
