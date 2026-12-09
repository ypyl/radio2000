//! Scenario test for an address that cannot be reached.

/// Scenario: an unreadable address is reported.
#[test]
fn an_unreadable_address_is_reported() {
    let address = "http://127.0.0.1:1/";
    let message = match radio2000::stream::open(address, |_| {}) {
        Ok(_) => panic!("the address answered"),
        Err(error) => error.to_string(),
    };
    assert!(
        message.contains(address),
        "the message does not name the address: {message}"
    );
}
