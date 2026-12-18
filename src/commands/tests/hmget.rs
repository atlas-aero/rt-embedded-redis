use crate::commands::helpers::CmdStr;
use crate::commands::hmget::HashMultiGetCommand;
use crate::commands::Command;
use alloc::vec;
use bytes::Bytes;
use redis_protocol::resp2::types::BytesFrame as Resp2Frame;
use redis_protocol::resp3::types::BytesFrame as Resp3Frame;

/// Both protocols must preserve duplicate names and arbitrary field bytes.
#[test]
fn encode_fields_in_order() {
    let binary = Bytes::from_static(b"\xff\0");
    let command = HashMultiGetCommand::new("hash", vec![binary.clone(), "x".into(), binary.clone()]);
    let resp2: Resp2Frame = command.encode();
    let resp3: Resp3Frame = command.encode();

    let args = [
        Bytes::from("HMGET"),
        "hash".into(),
        binary.clone(),
        "x".into(),
        binary,
    ];
    assert_eq!(
        resp2,
        Resp2Frame::Array(args.clone().map(Resp2Frame::BulkString).into())
    );
    assert_eq!(
        resp3,
        Resp3Frame::Array {
            data: args
                .map(|data| Resp3Frame::BlobString {
                    data,
                    attributes: None
                })
                .into(),
            attributes: None,
        }
    );
}

/// A missing field must keep its position between binary and empty values.
#[test]
fn decode_resp2_mixed_values() {
    let binary = Bytes::from_static(b"\xff\0");
    let frame = Resp2Frame::Array(vec![
        Resp2Frame::BulkString(binary.clone()),
        Resp2Frame::Null,
        Resp2Frame::BulkString(Bytes::new()),
    ]);

    let mut values = HashMultiGetCommand::new("hash", ["a", "b", "c"])
        .eval_response(frame)
        .unwrap()
        .into_iter();

    assert_eq!(values.next().unwrap().unwrap().to_bytes(), binary);
    assert!(values.next().unwrap().is_none());
    assert_eq!(values.next().unwrap().unwrap().as_str(), Some(""));
    assert!(values.next().is_none());
}

/// A missing hash yields a null entry for every field.
#[test]
fn decode_missing_hash() {
    let command = HashMultiGetCommand::new("hash", ["a", "b"]);
    let resp2 = Resp2Frame::Array(vec![Resp2Frame::Null; 2]);
    let resp3 = Resp3Frame::Array {
        data: vec![Resp3Frame::Null; 2],
        attributes: None,
    };

    for values in [
        command.eval_response(resp2).unwrap(),
        command.eval_response(resp3).unwrap(),
    ] {
        assert_eq!(values.len(), 2);
        assert!(values.iter().all(Option::is_none));
    }
}

/// Reject non-arrays, invalid elements and replies with the wrong number of values.
#[test]
fn reject_malformed_replies() {
    let command = HashMultiGetCommand::new("hash", ["field"]);

    assert!(command.eval_response(Resp2Frame::Null).is_err());
    assert!(command.eval_response(Resp2Frame::Array(vec![])).is_err());
    assert!(command.eval_response(Resp2Frame::Array(vec![Resp2Frame::Integer(1)])).is_err());

    assert!(command.eval_response(Resp3Frame::Null).is_err());
    for data in [
        vec![Resp3Frame::Null; 2],
        vec![CmdStr::new("invalid").to_simple()],
    ] {
        assert!(command
            .eval_response(Resp3Frame::Array {
                data,
                attributes: None
            })
            .is_err());
    }
}
