use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

pub(crate) fn random_range(range: u64) -> u64  {
	let hasher = RandomState::new().build_hasher();
	let output = hasher.finish() % range;

	output
}


#[cfg(test)]
mod tests {
	use crate::utils;

	#[test]
	fn get_random_test() {
		let random = utils::random_range(5);

		if random > 5 {
			assert!(false)
		}

		assert!(true)
	}
}
