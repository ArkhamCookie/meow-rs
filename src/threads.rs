use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
	id: usize,
	thread: thread::JoinHandle<()>,
}

pub(crate) struct ThreadPool {
	sender: mpsc::Sender<Job>,
	workers: Vec<Worker>,
}

impl Worker {
	fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
		let thread = thread::spawn(move || {
			while let Ok(job) = receiver.lock().unwrap().recv() {
				println!("Worker {} got a job; executing...", id);

				job();
			}
		});

		Worker { id, thread }
	}
}

impl ThreadPool {
	/// Creates a new ThreadPool
	///
	/// The size is the number of threads in the pool.
	///
	/// ## Panics
	///
	/// The `new` function will panic if the size is less then or equal to zero.
	pub(crate) fn new(size: usize) -> ThreadPool {
		assert!(size > 0);

		let (sender, receiver) = mpsc::channel();
		let receiver = Arc::new(Mutex::new(receiver));

		let mut workers = Vec::with_capacity(size);

		for id in 0..size {
			workers.push(Worker::new(id, Arc::clone(&receiver)));
		}

		ThreadPool { sender, workers }
	}

	pub(crate) fn execute<F>(&self, f: F)
	where
		F: FnOnce() + Send + 'static,
	{
		let job = Box::new(f);

		self.sender.send(job).unwrap();
	}
}
