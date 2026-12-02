// Copyright 2026 Petri Koistinen. Licensed under the Apache License, Version 2.0.
//! Property-based tests for the `relay-websocket-v1` CBOR join codec.

use proptest::prelude::*;
use refineid_relay_poc::protocol::{Join, JoinError, Purpose, Role, encode_join, parse_join};
use refineid_relay_poc::{PAIRING_TOKEN_SIZE, SESSION_TOKEN_SIZE};

fn arb_purpose() -> impl Strategy<Value = Purpose> {
    prop_oneof![Just(Purpose::Pairing), Just(Purpose::Session)]
}

fn arb_role() -> impl Strategy<Value = Role> {
    prop_oneof![Just(Role::Requester), Just(Role::Proxy)]
}

fn arb_valid_token() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        proptest::collection::vec(any::<u8>(), SESSION_TOKEN_SIZE),
        proptest::collection::vec(any::<u8>(), PAIRING_TOKEN_SIZE),
    ]
}

proptest! {
    #[test]
    fn valid_join_frames_round_trip(
        purpose in arb_purpose(),
        role in arb_role(),
        token in arb_valid_token(),
    ) {
        let join = Join { purpose, role, token };
        let wire = encode_join(&join);
        let decoded = parse_join(&wire).expect("valid encoded join parses");
        prop_assert_eq!(decoded, join);
    }

    #[test]
    fn invalid_token_lengths_are_rejected(
        purpose in arb_purpose(),
        role in arb_role(),
        token in proptest::collection::vec(any::<u8>(), 0..=64)
            .prop_filter("token length must not match valid sizes", |t| {
                t.len() != SESSION_TOKEN_SIZE && t.len() != PAIRING_TOKEN_SIZE
            }),
    ) {
        let join = Join { purpose, role, token };
        let wire = encode_join(&join);
        prop_assert_eq!(parse_join(&wire), Err(JoinError::BadToken));
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_reencode(
        bytes in proptest::collection::vec(any::<u8>(), 0..=256),
    ) {
        if let Ok(join) = parse_join(&bytes) {
            prop_assert!(
                join.token.len() == SESSION_TOKEN_SIZE || join.token.len() == PAIRING_TOKEN_SIZE
            );
            let reencoded = encode_join(&join);
            prop_assert_eq!(parse_join(&reencoded), Ok(join));
        }
    }
}
