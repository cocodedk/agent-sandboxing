//! The host a DNS query asks for, and one record per lookup.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::time::Instant;

use crate::constants::{
    DNS_FLAGS_AT, DNS_HEADER, DNS_LABEL_MAX, DNS_LABEL_SEP, DNS_QUESTIONS_AT, DNS_REPEAT,
    DNS_RESPONSE_BIT, SEEN_MAX,
};
use crate::sni::host_like;

/// The name in a DNS query's question, lowercased; None for a response or anything malformed.
pub fn query_name(packet: &[u8]) -> Option<String> {
    let (header, mut rest) = packet.split_at_checked(DNS_HEADER)?;
    let questions = u16::from_be_bytes([header[DNS_QUESTIONS_AT], header[DNS_QUESTIONS_AT + 1]]);
    if header[DNS_FLAGS_AT] & DNS_RESPONSE_BIT != 0 || questions == 0 {
        return None;
    }
    let mut labels = Vec::new();
    loop {
        let (&length, tail) = rest.split_first()?;
        if length == 0 {
            break;
        }
        if length > DNS_LABEL_MAX {
            return None;
        }
        let (label, tail) = tail.split_at_checked(usize::from(length))?;
        labels.push(std::str::from_utf8(label).ok()?);
        rest = tail;
    }
    let name = labels.join(DNS_LABEL_SEP);
    host_like(&name).then(|| name.to_ascii_lowercase())
}

/// When each pid last looked up each host, keyed by a hash (a u64: bounded size): the same host again
/// within DNS_REPEAT is the same lookup.
#[derive(Default)]
pub struct Lookups {
    last: HashMap<u64, Instant>,
    keys: RandomState,
}

impl Lookups {
    /// False for a repeat; a repeat keeps the first time, so a window is never stretched. Case and a final dot
    /// do not count.
    pub fn fresh(&mut self, pid: i64, host: &str, now: Instant) -> bool {
        if self.last.len() >= SEEN_MAX {
            self.last.clear();
        }
        let host = host.trim_end_matches(DNS_LABEL_SEP).to_ascii_lowercase();
        let key = self.keys.hash_one((pid, host));
        if let Some(&at) = self.last.get(&key)
            && now.saturating_duration_since(at) < DNS_REPEAT
        {
            return false;
        }
        self.last.insert(key, now);
        true
    }
}

#[cfg(test)]
#[path = "dns_tests.rs"]
pub(crate) mod tests;
