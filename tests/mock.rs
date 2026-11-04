//! Tests http requests for `meow-rs`.

#[cfg(test)]
mod tests {
	use httpmock::prelude::*;

	#[test]
	fn basic_mock_test() {
		let server = MockServer::start();
		let version = env!("CARGO_PKG_VERSION");
		let contents = format!("v{}", version);

		let mock = server.mock(|when, then| {
			when.method("GET")
				.path("/version");
			then.status(200)
				.header("content-type", "text/json")
				.body(contents);
		});

		let response = reqwest::blocking::get(server.url("/version")).unwrap();

		mock.assert();

		assert_eq!(response.status(), 200);
	}

}
