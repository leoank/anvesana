//! Machine access for anvesana's measurements: what the CPU is made of ([`topology`]), where a
//! thread runs ([`placement`]), how time is read ([`timer`]), memory with a chosen page size
//! ([`mem`]), memory that holds generated code ([`exec`]), the cycle counter ([`pmu`]) and
//! the host's name, kernel and local time for records ([`host`]).
//!
//! Linux and macOS on aarch64 and x86_64. Anything an OS cannot do returns
//! [`Unsupported`] rather than silently doing something else.

pub mod exec;
pub mod host;
pub mod mem;
pub mod placement;
pub mod pmu;
pub mod timer;
pub mod topology;

/// An operation this OS or architecture does not offer, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unsupported: {}", self.0)
    }
}
impl std::error::Error for Unsupported {}
