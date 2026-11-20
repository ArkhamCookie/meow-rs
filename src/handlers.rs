use std::fs;
use std::io;

/// HTTP [request methods](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods)
#[derive(Debug, PartialEq)]
pub(crate) enum Method {
	/// [GET request method](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods/GET)
	GET,
}

impl Method {
	/// Parse and create a `Method` from `&str`
	pub(crate) fn new(method: &str) -> Self {
		match method {
			"GET" => Self::GET,
			_ => {
				todo!("handle all types of requests")
			}
		}
	}
}

pub(crate) struct Request {
	pub(crate) method: Method,
	pub(crate) path: String,
}

impl Request {
	/// Create a new `Request`
	pub(crate) fn new(method: Method, path: String) -> Self {
		Self {
			method,
			path: String::from(path),
		}
	}

	/// Returns `response` or `Error` as `Result`
	///
	/// TODO: Better docs
	fn get(self) -> Result<String, io::Error> {
		let path = self.path;

		let mut status_line = "HTTP/1.1 200 OK";

		let mut file_type = None;

		if path.ends_with(".css") {
			file_type = Some("text/css")
		} else if path.ends_with(".js") {
			file_type = Some("application/javascript")
		} else if path.ends_with(".html") {
			file_type = Some("text/html")
		}

		if file_type.is_some() {
			let contents = fs::read_to_string(&path);

			if contents.is_err() {
				eprintln!("[ERROR]: Issue getting {} file", &path);
				eprintln!("[ERROR]: {}", &contents.as_ref().unwrap_err());

				return contents;
			};

			let contents = contents.unwrap();

			return Ok(format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
				status_line,
				contents.len(),
				file_type.unwrap(),
				contents
			));
		}

		// Check if file is binary we plan to handle
		if path.ends_with(".png") {
			file_type = Some("image/png")
		} else if path.ends_with(".jpg") {
			file_type = Some("image/jpg")
		} else if path.ends_with(".ico") {
			file_type = Some("image/x-icon")
		}

		if file_type.is_none() {
			let contents = match path.as_str() {
				// Homepage
				"./" => {
					file_type = Some("text/html");
					fs::read_to_string("./web/html/home.html")
				}
				// Version JSON
				"./version" => {
					file_type = Some("application/json");

					let version = env!("CARGO_PKG_VERSION");
					Ok(format!("{{\"version\": \"{}\"}}", version))
				}
				_ => {
					file_type = Some("text/html");
					eprintln!("[ERROR] unknown path {}", &path);
					fs::read_to_string("./web/html/500.html")
				}
			};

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

			return Ok(format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
				status_line,
				contents.len(),
				file_type.unwrap(),
				contents
			));
		}

		// TODO: Handle binary files...
		println!("not handling {} (yet)...", &path);
		return Ok(String::new());

		// TODO: Make Err better
		return Err(io::Error::new(io::ErrorKind::Other, "error"));
	}

	/// Fetch a path using `Request`'s `Method`
	pub(crate) fn fetch(self) -> Result<String, io::Error> {
		match self.method {
			Method::GET => self.get(),
		}
	}
}
