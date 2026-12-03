//! Query names from real queries, malformed packets, and one record per lookup.

use std::time::{Duration, Instant};

use super::{Lookups, query_name};
use crate::constants::DNS_REPEAT;
use crate::sni::from_hex;

/// Captured on this machine: glibc's AAAA query from getent, dig's A query with a cookie, a hand-made one.
const GETENT: &str = "9b 37 01 20 00 01 00 00 00 00 00 01 06 67 65 74 65 6e 74 07 65 78 61 6d 70 6c 65 03 6e 65 74 00 00 1c 00 01 00 00 29 04 b0 00 00 00 00 00 00";
const DIG: &str = "2c 95 01 20 00 01 00 00 00 00 00 01 03 64 69 67 07 65 78 61 6d 70 6c 65 03 63 6f 6d 00 00 01 00 01 00 00 29 04 d0 00 00 00 00 00 0c 00 0a 00 08 36 67 ee 1d a4 c6 ef 48";
pub(crate) const SENDTO: &str = "12 34 01 00 00 01 00 00 00 00 00 00 06 73 65 6e 64 74 6f 07 65 78 61 6d 70 6c 65 03 6f 72 67 00 00 01 00 01";

fn name(hex: &str) -> Option<String> {
    query_name(&from_hex(hex).unwrap())
}

#[test]
fn real_queries_give_their_name() {
    assert_eq!(name(GETENT).as_deref(), Some("getent.example.net"));
    assert_eq!(name(DIG).as_deref(), Some("dig.example.com"));
    assert_eq!(name(SENDTO).as_deref(), Some("sendto.example.org"));
}

#[test]
fn names_are_lowercased() {
    let upper = SENDTO.replace("73 65 6e 64 74 6f", "53 45 4e 44 54 4f");
    assert_eq!(name(&upper).as_deref(), Some("sendto.example.org"));
}

#[test]
fn responses_and_malformed_packets_give_none() {
    let response = SENDTO.replacen("01 00", "81 80", 1);
    let pointer = SENDTO.replace("06 73 65 6e 64 74 6f", "c0 0c");
    let no_question = SENDTO.replacen("00 01 00 00", "00 00 00 00", 1);
    let odd_char = SENDTO.replace("73 65 6e 64 74 6f", "73 65 0a 64 74 6f");
    let cut = &SENDTO[..SENDTO.len() - 30];
    for packet in [
        response.as_str(),
        &pointer,
        &no_question,
        &odd_char,
        cut,
        "12 34 01 00",
    ] {
        assert_eq!(name(packet), None, "{packet}");
    }
}

#[test]
fn a_repeat_within_the_window_is_the_same_lookup() {
    let start = Instant::now();
    let mut lookups = Lookups::default();
    assert!(lookups.fresh(9, "Example.org", start));
    assert!(!lookups.fresh(9, "example.org", start + Duration::from_millis(500)));
    assert!(lookups.fresh(8, "example.org", start)); // another process
    assert!(lookups.fresh(9, "example.net", start));
    assert!(!lookups.fresh(9, "example.org.", start)); // between two names, and with a final dot
    assert!(lookups.fresh(9, "example.net", start + DNS_REPEAT));
}

#[test]
fn repeats_do_not_stretch_the_window() {
    let start = Instant::now();
    let mut lookups = Lookups::default();
    assert!(lookups.fresh(9, "example.org", start));
    assert!(!lookups.fresh(9, "example.org", start + DNS_REPEAT * 3 / 4));
    assert!(lookups.fresh(9, "example.org", start + DNS_REPEAT * 3 / 2));
}
