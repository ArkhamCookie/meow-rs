use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
	id: usize,
	thread: thread::JoinHandle<()>,
}

pub(crate) struct ThreadPool {
	sender: Option<mpsc::Sender<Job>>,
	workers: Vec<Worker>,
}

impl Worker {
	fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
		let thread = thread::spawn(move || {
			loop {
				let message = receiver.lock().unwrap().recv();

				match message {
					Ok(job) => {
						println!("[INFO]: Worker {} got a job; executing...", id);

						job();

						println!("[INFO]: Worker {} done with job", id);
					}
					Err(_) => {
						println!("[WARNING]: Worker {} disconnected; shutting down...", id);

						break;
					}
				}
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

		ThreadPool {
			sender: Some(sender),
			workers,
		}
	}

	pub(crate) fn execute<F>(&self, f: F)
	where
		F: FnOnce() + Send + 'static,
	{
		let job = Box::new(f);

		self.sender.as_ref().unwrap().send(job).unwrap();
	}
}

impl Drop for ThreadPool {
	fn drop(&mut self) {
		drop(self.sender.take());

		for worker in self.workers.drain(..) {
			println!("Shutting down Worker {}", worker.id);

			worker.thread.join().unwrap();
		}
	}
}
