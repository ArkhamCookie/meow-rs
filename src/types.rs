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
				dbg!(method);
				todo!("handle all types of requests")
			}
		}
	}
}
