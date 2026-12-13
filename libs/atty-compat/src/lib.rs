//! Compatibility for bindgen's older clap and env_logger dependencies.
use std::io::{self, IsTerminal};

#[derive(Clone, Copy, Debug)]
pub enum Stream {
    Stdin,
    Stdout,
    Stderr,
}

pub fn is(stream: Stream) -> bool {
    match stream {
        Stream::Stdin => io::stdin().is_terminal(),
        Stream::Stdout => io::stdout().is_terminal(),
        Stream::Stderr => io::stderr().is_terminal(),
    }
}

pub fn isnt(stream: Stream) -> bool {
    !is(stream)
}
