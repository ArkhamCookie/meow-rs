pub(crate) struct Config {
	pub(crate) token: String,
}

impl Config {
	pub(crate) fn get_config() -> Self {
		let token = option_env!("TOKEN");

		if token.is_some() {
			return Self {
				token: String::from(token.expect("should be defined")),
			}
		}

		println!("[INFO]: Using default bearer token");

		Self {
			token: String::from("password"),
		}
	}
}
