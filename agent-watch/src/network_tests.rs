//! Network records: every contact kept, and TLS site names.

use serde_json::json;

use super::tests::{events, printf};
use crate::dns::tests::SENDTO;

const CURL: &str = include_str!("fixtures/curl-hello.hex");

fn tls(hello: &str) -> String {
    printf("tls", 9, 7, "curl", &["443", "93.184.215.14", hello.trim()])
}

#[test]
fn a_hello_gives_the_site_its_address_and_port() {
    let records = events().handle(&tls(CURL));
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(
        (
            &record["kind"],
            &record["host"],
            &record["addr"],
            &record["port"]
        ),
        (
            &json!("tls"),
            &json!("example.org"),
            &json!("93.184.215.14"),
            &json!(443)
        )
    );
}

#[test]
fn a_hello_without_a_site_name_gives_nothing() {
    assert!(events().handle(&tls("16 03 01 00")).is_empty());
}

fn query(hex: &str) -> String {
    printf("query", 9, 7, "dig", &[hex])
}

#[test]
fn a_dns_query_gives_a_dns_record_with_its_name() {
    let records = events().handle(&query(SENDTO));
    assert_eq!(
        (records.len(), &records[0]["kind"], &records[0]["host"]),
        (1, &json!("dns"), &json!("sendto.example.org"))
    );
}

#[test]
fn a_lookup_and_its_query_are_one_record_and_a_response_none() {
    let mut events = events();
    let lookup = printf("dns", 9, 7, "curl", &["sendto.example.org"]);
    assert_eq!(events.handle(&lookup).len(), 1);
    assert!(events.handle(&query(SENDTO)).is_empty()); // the same pid and host, just after
    assert!(
        events
            .handle(&query("12 34 81 80 00 01 00 00 00 00 00 00 00"))
            .is_empty()
    );
}

#[test]
fn repeated_contacts_are_all_kept() {
    let mut events = events();
    let connect = printf("connect", 9, 7, "curl", &["443", "93.184.215.14"]);
    for line in [&connect, &tls(CURL)] {
        assert_eq!(events.handle(line).len(), 1);
        assert_eq!(events.handle(line).len(), 1);
    }
    // A lookup is kept each time too, but the same name from the same process within 2 s is one lookup.
    let lookup = |pid: i64| printf("dns", pid, 7, "curl", &["example.org"]);
    assert_eq!(events.handle(&lookup(9)).len(), 1);
    assert_eq!(events.handle(&lookup(10)).len(), 1);
}
