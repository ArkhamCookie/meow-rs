use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::net::TcpStream;

use crate::config::Config;
use crate::types::{Method, RandomImageOutput};
use crate::utils;

///
///
/// TODO: headers
pub(crate) struct Request {
	pub(crate) headers: HashMap<String, String>,
	pub(crate) method: Method,
	pub(crate) options: HashMap<String, String>,
	pub(crate) path: String,
}

impl Request {
	pub(crate) fn new_from_stream(stream: &TcpStream) -> Self {
		let mut buf_reader = BufReader::new(stream);
		let mut first_line = String::new();
		let _ = buf_reader.read_line(&mut first_line);

		let request_line = first_line.lines().next().expect("should be a request line");

		let mut request_parts = request_line.split_whitespace();
		let method = Method::new(request_parts.next().expect("should be a method"));
		let mut path_and_options: Vec<&str> = request_parts
			.next()
			.expect("should have a path (and maybe options)")
			.split('?')
			.collect();
		let path = format!(".{}", path_and_options[0]);
		let mut options = HashMap::new();
		if path_and_options.len() > 1 {
			path_and_options.remove(0);

			for option in path_and_options {
				if let Some((key, value)) = option.split_once('=') {
					options.insert(key.to_string(), value.to_string());
				}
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

	fn get_401(&self) -> Vec<u8> {
		let status_line = String::from("HTTP/1.1 401 Unauthorized");
		let file_type = "text/html";
		let contents = fs::read_to_string("./web/html/401.html")
			.expect("should be able to find and read 401 page");
		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
			status_line,
			contents.len(),
			file_type,
			contents
		);

		content_text.bytes().collect()
	}

	fn get_404(&self) -> Vec<u8> {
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

		content_text.bytes().collect()
	}

	pub(crate) fn get_500(&self) -> Vec<u8> {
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

		content_text.bytes().collect()
	}

	fn get_binary(&self) -> Result<Vec<u8>, io::Error> {
		let path = &self.path;

		if path.as_str() == "./favicon.ico" {
			let binary = fs::read("./web/static/favicon.ico")
				.expect("should be able to find and get favicon");

			return Ok(binary);
		}

		let content_binary = fs::read(path);

		match content_binary {
			Ok(contents_binary) => {
				return Ok(contents_binary);
			}
			Err(error) => {
				return Err(error);
			}
		}
	}

	fn get_random_image(&self, just_path: bool) -> RandomImageOutput {
		let path = &self.path;
		let status_line;

		let files =
			fs::read_dir("./web/static/images").expect("should be able to find image directory");
		let mut images = Vec::new();

		for file in files {
			images.push(file);
		}

		let random = utils::random_range(images.len() as u64);
		let image = images[random as usize]
			.as_ref()
			.expect("should be able to get image");
		let image_name = image
			.file_name()
			.into_string()
			.expect("should be able to convert to String");
		let image = format!("./web/static/images/{}", image_name);

		if just_path {
			return RandomImageOutput::Path(image);
		}

		let content_binary = fs::read(image);

		match content_binary {
			Ok(content_binary) => {
				return RandomImageOutput::Binary(content_binary, image_name);
			}
			Err(error) => match error.kind() {
				io::ErrorKind::NotFound => {
					eprintln!("[WARNING]: 404 `{}`", path);

					status_line = String::from("HTTP/1.1 404 Not Found");
				}
				_ => {
					eprintln!("[ERROR]: Issue getting `{}` file", path);
					eprintln!("[ERROR]: {}", error);

					status_line = String::from("HTTP/1.1 500 Internal Server Error");
				}
			},
		};

		return RandomImageOutput::ErrorStatus(status_line);
	}

	fn get_html(&self) -> Result<Vec<u8>, io::Error> {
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

				Ok(content_text.bytes().collect())
			}
			Err(error) => match error.kind() {
				io::ErrorKind::NotFound => {
					eprintln!("[WARNING]: 404 `{}`", path);
					return Ok(self.get_404());
				}
				_ => {
					eprintln!("[ERROR]: Issue getting `{}` file", path);
					eprintln!("[ERROR]: {}", error);

					return Ok(self.get_500());
				}
			},
		}
	}

	fn get_random_html(&self) -> Vec<u8> {
		let status_line = String::from("HTTP/1.1 200 Ok");
		let file_type = "text/html";
		let contents = fs::read_to_string("./web/html/random.html");

		let mut contents = match contents {
			Ok(contents) => contents,
			Err(error) => {
				eprintln!("[ERROR]: {}", error);

				return self.get_500();
			}
		};

		let image = match self.get_random_image(true) {
			RandomImageOutput::Path(path) => path,
			_ => {
				eprintln!("[ERROR]: Failed to get path for random image");

				return self.get_500();
			}
		};

		contents = contents.replace("{{}}", &image);

		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
			status_line,
			contents.len(),
			file_type,
			contents
		);

		content_text.bytes().collect()
	}

	fn get_path(&self) -> Vec<u8> {
		let path = &self.path;
		let headers = &self.headers;
		let options = &self.options;
		let mut status_line = String::from("HTTP/1.1 200 OK");
		let mut file_type = None;

		if headers.contains_key("Content-Type") {
			match headers["Content-Type"].as_str() {
				"application/json" => file_type = Some("application/json"),
				"text/html" => file_type = Some("text/html"),
				_ => eprintln!(
					"[WARNING]: Unknown header type: '{}'",
					headers["Content-Type"]
				),
			}
		}

		// Handle unknown file type by giving default file type
		if file_type.is_none() {
			let contents = match path.as_str() {
				"./" => {
					file_type = Some("text/html");
					fs::read_to_string("./web/html/home.html")
				}
				"./random" => {
					if options.contains_key("raw") {
						if options["raw"] == "true" {
							let mut image_file = match self.get_random_image(false) {
								RandomImageOutput::Binary(binary, file_name) => (binary, file_name),
								RandomImageOutput::ErrorStatus(error_status) => {
									eprintln![
										"[ERROR]: Got error status '{}' (when fetching random image)",
										error_status
									];

									return self.get_500();
								}
								_ => {
									eprintln!("[ERROR]: Failed to get random image file binary");

									return self.get_500();
								}
							};

							let full_file_type = image_file.1.split('.').last();
							let full_file_type_string;

							match full_file_type {
								Some(full_file_type) => {
									full_file_type_string = format!("image/{}", full_file_type);
									file_type = Some(full_file_type_string.as_str());
								}
								None => {
									eprintln!(
										"[WARNING: No file type found for {} (defaulting to `image/png`)",
										image_file.1
									);

									file_type = Some("image/png")
								}
							}

							let content_text = format!(
								"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n",
								status_line,
								image_file.0.len(),
								file_type.expect("file_type should be defined by now"),
							);

							let mut bytes: Vec<u8> = content_text.bytes().collect();
							bytes.append(&mut image_file.0);

							return bytes;
						}
					}

					return self.get_random_html();
				}
				"./version" => {
					file_type = Some("application/json");

					let version = env!("CARGO_PKG_VERSION");
					Ok(format!("{{\"version\": \"{}\"}}", version))
				}
				_ => return self.get_404(),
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
				file_type.expect("file_type should be defined by now"),
				contents
			);

			return content_text.bytes().collect();
		}

		let contents = match file_type.expect("should be defined by now") {
			"application/json" => match path.as_str() {
				"./random" => {
					let mut image_path = format!("/static/images/{}", self.get_random_image(true));
					image_path = image_path.replace("./", "");
					let image_name = &image_path.split('/').last();

					if image_name.is_none() {
						eprintln!("[WARNING]: Failed to get image name");
						return self.get_500();
					}

					format!(
						"{{\"path\": \"{}\", \"name\": \"{}\"}}",
						image_path,
						image_name.expect("should have name")
					)
				}
				"./version" => {
					let version = env!("CARGO_PKG_VERSION");
					format!("{{\"version\": \"{}\"}}", version)
				}
				_ => return self.get_404(),
			},
			"text/html" => match path.as_str() {
				"./" => fs::read_to_string("./web/html/home.html")
					.expect("should be able to find and read home page"),
				_ => return self.get_404(),
			},
			_ => unreachable!(
				"should be unreachable as unknown Content-Type would be defined as `None` earlier"
			),
		};

		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: {}\r\n\r\n{}",
			status_line,
			contents.len(),
			file_type.expect("should be defined by now"),
			contents
		);

		content_text.bytes().collect()
	}

	fn post(&self) -> Result<Vec<u8>, io::Error> {
		let _path = &self.path;
		let headers = &self.headers;
		let _options = &self.options;
		let status_line = String::from("HTTP/1.1 200 OK");

		if !headers.contains_key("Authorization") {
			return Ok(self.get_401());
		}
		let given_token = &headers["Authorization"].trim_prefix("Bearer ");
		let config = Config::get_config();

		if given_token != &config.token {
			return Ok(self.get_401());
		}

		let contents = "authorized!";

		let content_text = format!(
			"{}\r\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{}",
			status_line,
			contents.len(),
			contents
		);

		return Ok(content_text.bytes().collect());
	}

	/// Returns `Response` or `Vec<u8>` as `Result`
	///
	/// TODO: Better docs
	fn get(&self) -> Result<Vec<u8>, io::Error> {
		let path = &self.path;
		let status_line = String::from("HTTP/1.1 200 OK");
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
						file_type.expect("file_type should be defined in this scope"),
						contents
					);

					return Ok(content_text.bytes().collect());
				}
				Err(error) => match error.kind() {
					io::ErrorKind::NotFound => {
						eprintln!("[WARNING]: 404 `{}`", path);
						return Ok(self.get_404());
					}
					_ => {
						eprintln!("[ERROR]: Issue getting `{}` file", path);
						eprintln!("[ERROR]: {}", error);

						return Ok(self.get_500());
					}
				},
			}
		}

		// Check if file is binary we plan to handle
		if path.ends_with(".ico") {
			file_type = Some("image/x-icon")
		} else if path.ends_with(".gif") {
			file_type = Some("image/gif")
		} else if path.ends_with(".jpg") {
			file_type = Some("image/jpg")
		} else if path.ends_with(".png") {
			file_type = Some("image/png")
		}

		if file_type.is_none() {
			return Ok(self.get_path());
		}

		let response = self.get_binary();

		match response {
			Ok(response) => {
				return Ok(response.clone());
			}
			Err(error) => match error.kind() {
				io::ErrorKind::NotFound => {
					eprintln!("[WARNING]: 404 `{}`", path);
					return Ok(self.get_404());
				}
				_ => {
					eprintln!("[ERROR]: Issue getting `{}` file", path);
					eprintln!("[ERROR]: {}", error);

					return Ok(self.get_500());
				}
			},
		}
	}

	/// Fetch a path using `Fetch`'s `Method`
	pub(crate) fn fetch(&self) -> Result<Vec<u8>, io::Error> {
		match self.method {
			Method::POST => self.post(),
			Method::GET => self.get(),
		}
	}
}
