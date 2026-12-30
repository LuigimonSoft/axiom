use super::diagnostic::{Failure, Location, Rank};

pub const RAW_UNIT: usize = 2 * 1024 * 1024;
pub const RAW_AGGREGATE: usize = 3 * 1024 * 1024;
pub const CANONICAL_UNIT: usize = 1024 * 1024;
pub const CANONICAL_AGGREGATE: usize = 2 * 1024 * 1024;
pub const WORK: u64 = 16_777_216;
pub const TOKENS: usize = 131_072;
pub const RAW_TOKEN: usize = 24_576;
pub const STRING: usize = 4096;
pub const DEPTH: usize = 32;
pub const DIAGNOSTIC: usize = 65_536;

#[derive(Default)]
pub struct Budget {
    used: u64,
    pub tokens: usize,
}

impl Budget {
    pub fn charge(
        &mut self,
        n: usize,
        rank: Rank,
        location: Option<Location>,
    ) -> Result<(), Failure> {
        match self.used.checked_add(n as u64) {
            Some(next) if next <= WORK => {
                self.used = next;
                Ok(())
            }
            _ => Err(Failure::new("LIMIT.WORK", rank, location)),
        }
    }
}
