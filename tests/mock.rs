//! Tests http requests for `meow-rs`.

#[cfg(test)]
mod tests {
	use httpmock::prelude::*;

	#[test]
	fn version_test() {
		let server = MockServer::start();

		let mock = server.mock(|when, then| {
			when.method("GET").path("/version");
			then.status(200);
		});

		let response = reqwest::blocking::get(server.url("/version")).unwrap();

		mock.assert();

		assert_eq!(response.status(), 200);
	}
}
