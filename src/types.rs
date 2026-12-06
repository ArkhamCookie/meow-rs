use std::fmt;

/// HTTP [request methods](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods)
#[derive(Debug, PartialEq)]
pub(crate) enum Method {
	/// [GET request method](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Methods/GET)
	GET,
}

#[derive(Debug)]
pub(crate) enum RandomImageOutput {
	Path(String),
	ErrorStatus(String),
	Binary(Vec<u8>),
}

#[derive(Clone)]
pub(crate) struct Response {
	pub(crate) status_line: String,
	pub(crate) content_binary: Option<Vec<u8>>,
	pub(crate) content_text: Option<String>,
}

impl Method {
	/// Parse and create a `Method` from `&str`
	pub(crate) fn new(method: &str) -> Self {
		match method {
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
			Self::Binary(_) => write!(f, "random image binary"),
			Self::ErrorStatus(status) => write!(f, "{}", status),
			Self::Path(path) => write!(f, "{}", path),
		}
	}
}
