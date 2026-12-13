use std::fmt;

/// HTTP [request methods](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods)
#[derive(Debug, PartialEq)]
pub(crate) enum Method {
	/// [POST request method](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods/POST)
	POST,
	/// [GET request method](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods/GET)
	GET,
}

#[derive(Debug)]
pub(crate) enum RandomImageOutput {
	Path(String),
	ErrorStatus(String),
	Binary(Vec<u8>, String),
}

impl Method {
	/// Parse and create a `Method` from `&str`
	pub(crate) fn new(method: &str) -> Self {
		match method {
			"POST" => Self::POST,
			"GET" => Self::GET,
			_ => {
				dbg!(method);
				todo!("handle all types of requests")
			}
		}
	}
}

impl fmt::Display for RandomImageOutput {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Binary(_, file_name) => write!(f, "random image binary file {}", file_name),
			Self::ErrorStatus(status) => write!(f, "{}", status),
			Self::Path(path) => write!(f, "{}", path),
		}
	}
}
