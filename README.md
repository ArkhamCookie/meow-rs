# meow-rs

A simple http server for displaying images of your pets!

## Running

I recommend using [Docker](https://www.docker.com/) or [Podman](https://podman.io/) for production and Cargo for development/testing.

### Docker

```shell
docker build . --tag meow-rs
docker container run --detach --publish 7878:7878 localhost/meow-rs:latest
```

### Podman

```shell
podman build . --tag meow-rs
podman run --detach --publish 7878:7878 localhost/meow-rs:latest
```

### Cargo

```shell
cargo run
```

## Goals

### Be a Fun Learning Experience

The primary goal of `meow-rs` is to learn and have fun!

### Be Simple

`meow-rs` should be simple for people to use and simple to understand.
Anyone (with a background in Rust) should be able to understand the code without too much effort.

### Be Lightweight

While [crates](https://crates.io/) are great and very powerful,
one of the goals of `meow-rs` is to be as lightweight as possible.
This has the added effect of making it [simpler](#be-simple) and more auditable.

## Attributions

- [Favicon](https://www.favicon.cc/?action=icon&file_id=1125009) by [stellaw](https://www.favicon.cc/?action=icon_list&user_id=704302)

### Resources Used

- [The Rust Programming Language — Chapter 21](https://doc.rust-lang.org/stable/book/ch21-00-final-project-a-web-server.html) — For the base start of the server
- [PriyanshuPz/rust-server](https://github.com/PriyanshuPz/rust-server) — For inspiration on handling headers

## Testing Libraries

- [httpmock](https://httpmock.rs/)
  - [reqwest](https://docs.rs/reqwest/latest/reqwest/)
