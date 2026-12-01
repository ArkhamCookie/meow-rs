use std::fs;
use std::io;

use crate::types::Method;

pub(crate) struct Fetch {
	pub(crate) method: Method,
	pub(crate) path: String,
}

#[derive(Clone)]
pub(crate) struct Response {
	pub(crate) status_line: String,
	pub(crate) content_binary: Option<Vec<u8>>,
	pub(crate) content_text: Option<String>,
}

impl Fetch {
	/// Create a new `Fetch`
	pub(crate) fn new(method: Method, path: String) -> Self {
		Self {
			method,
			path: String::from(path),
		}
	}

	fn get_404(&self) -> Response {
		let status_line = String::from("HTTP/1.1 404 Not Found");
		let file_type = "text/html";
		let contents = fs::read_to_string("./web/html/404.html")
			.expect("should be able to find and read 404 page");
		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
			status_line,
			contents.len(),
			file_type,
			contents
		);

		Response {
			status_line,
			content_binary: None,
			content_text: Some(content_text),
		}
	}

	fn get_500(&self) -> Response {
		let status_line = String::from("HTTP/1.1 500 Internal Server Error");
		let file_type = "text/html";
		let contents = fs::read_to_string("./web/html/500.html")
			.expect("should be able to find and read 500 page");
		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
			status_line,
			contents.len(),
			file_type,
			contents
		);

		Response {
			status_line,
			content_binary: None,
			content_text: Some(content_text),
		}
	}

	fn get_binary(&self) -> Result<Response, io::Error> {
		let path = &self.path;
		let mut status_line = String::from("HTTP/1.1 200 OK");
		let mut file_type = None;

		if path.as_str() == "./favicon.ico" {
			let binary = fs::read("./web/static/favicon.ico")
				.expect("should be able to find and get favicon");

			return Ok(Response {
				status_line,
				content_binary: Some(binary),
				content_text: None,
			});
		}

		if path.ends_with(".png") {
			file_type = Some("image/png")
		} else if path.ends_with(".jpg") {
			file_type = Some("image/jpg")
		} else if path.ends_with(".ico") {
			file_type = Some("image/x-icon")
		}

		if file_type.is_none() {
			return Ok(self.get_500());
		}

		let content_binary = fs::read(path);

		match content_binary {
			Ok(contents_binary) => {
				return Ok(Response {
					status_line,
					content_binary: Some(contents_binary),
					content_text: None,
				});
			}
			Err(error) => {
				match error.kind() {
					io::ErrorKind::NotFound => {
						eprintln!("[WARNING]: 404 `{}`", path);

						status_line = String::from("HTTP/1.1 404 Not Found");
					}
					_ => {
						eprintln!("[ERROR]: Issue getting `{}` file", path);
						eprintln!("[ERROR]: {}", error);

						status_line = String::from("HTTP/1.1 500 Internal Server Error");
					}
				}

				return Ok(Response {
					status_line,
					content_binary: None,
					content_text: None,
				});
			}
		}
	}

	fn get_html(&self) -> Result<Response, io::Error> {
		let path = &self.path;
		let status_line = String::from("HTTP/1.1 200 Ok");
		let file_type = "text/html";

		let contents = fs::read_to_string(&path);

		match contents {
			Ok(contents) => {
				let content_text = format!(
					"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
					status_line,
					contents.len(),
					file_type,
					contents
				);

				return Ok(Response {
					status_line,
					content_binary: None,
					content_text: Some(content_text),
				});
			}
			Err(error) => {
				// Try to find html file with full path if not found
				let full_path = format!("./web/html/{}", &path);
				let full_path_contents = fs::read_to_string(full_path);

				if full_path_contents.is_ok() {
					let contents = full_path_contents.unwrap();

					let content_text = format!(
						"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
						status_line,
						contents.len(),
						file_type,
						contents
					);

					return Ok(Response {
						status_line,
						content_binary: None,
						content_text: Some(content_text),
					});
				}

				match error.kind() {
					io::ErrorKind::NotFound => {
						eprintln!("[WARNING]: 404 `{}`", path);
						return Ok(self.get_404());
					}
					_ => {
						eprintln!("[ERROR]: Issue getting `{}` file", path);
						eprintln!("[ERROR]: {}", error);

						return Ok(self.get_500());
					}
				}
			}
		}
	}

	/// Returns `Response` or `Error` as `Result`
	///
	/// TODO: Better docs
	fn get(&self) -> Result<Response, io::Error> {
		let path = &self.path;
		let mut status_line = String::from("HTTP/1.1 200 OK");
		let mut file_type = None;

		if path.ends_with(".css") {
			file_type = Some("text/css")
		} else if path.ends_with(".js") {
			file_type = Some("application/javascript")
		} else if path.ends_with(".html") {
			return self.get_html();
		}

		if file_type.is_some() {
			let contents = fs::read_to_string(&path);

			match contents {
				Ok(contents) => {
					let content_text = format!(
						"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
						status_line,
						contents.len(),
						file_type.unwrap(),
						contents
					);

					return Ok(Response {
						status_line,
						content_binary: None,
						content_text: Some(content_text),
					})
				}
				Err(error) => {
					match error.kind() {
						io::ErrorKind::NotFound => {
							eprintln!("[WARNING]: 404 `{}`", path);
							return Ok(self.get_404());
						}
						_ => {
							eprintln!("[ERROR]: Issue getting `{}` file", path);
							eprintln!("[ERROR]: {}", error);

							return Ok(self.get_500());
						}
					}
				}
			}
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
				_ => return Ok(self.get_404()),
			};

			let contents = match contents {
				Ok(contents) => contents,
				Err(error) => {
					eprintln!("[ERROR]: Issue getting {} file", &path);
					eprintln!("[ERROR]: {}", error);
					status_line = String::from("500 INTERAL SERVER ERROR");
					fs::read_to_string("./web/html/500.html")
						.expect("should be able to find and read default error (500) page")
				}
			};

			let content_text = format!(
				"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
				status_line,
				contents.len(),
				file_type.unwrap(),
				contents
			);

			return Ok(Response {
				status_line: String::from(status_line),
				content_binary: None,
				content_text: Some(content_text),
			});
		}

		let response = &self.get_binary();

		match response {
			Ok(response) => {
				return Ok(response.clone());
			}
			Err(error) => {
				match error.kind() {
					io::ErrorKind::NotFound => {
						eprintln!("[WARNING]: 404 `{}`", path);
						return Ok(self.get_404());
					}
					_ => {
						eprintln!("[ERROR]: Issue getting `{}` file", path);
						eprintln!("[ERROR]: {}", error);

						return Ok(self.get_500());
					}
				}
			}
		}
	}

	/// Fetch a path using `Fetch`'s `Method`
	pub(crate) fn fetch(&self) -> Result<Response, io::Error> {
		match self.method {
			Method::GET => self.get(),
		}
	}
}
