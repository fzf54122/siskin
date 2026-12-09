use super::*;

fn apc(parser: &mut Parser, body: &str) -> Option<Result<Transfer, GraphicsError>> {
    let mut result = None;
    for &byte in [b"\x1b_G".as_slice(), body.as_bytes(), b"\x1b\\"]
        .concat()
        .iter()
    {
        if let Some(event) = parser.advance(byte) {
            assert!(result.replace(event).is_none());
        }
    }
    result
}

#[test]
fn a_direct_image_retains_its_placement_and_pixels() {
    let result = apc(
        &mut Parser::default(),
        "a=T,f=32,s=1,v=1,i=42,c=2,r=3,C=1,q=2;AQIDBA==",
    )
    .unwrap()
    .unwrap();
    assert_eq!(result.control.action, Action::TransmitAndPlace);
    assert_eq!(result.control.format, Format::Rgba);
    assert_eq!(result.control.image_id, 42);
    assert_eq!(result.control.columns, 2);
    assert_eq!(result.control.rows, 3);
    assert!(result.control.keep_cursor);
    assert_eq!(result.control.quiet, 2);
    assert_eq!(result.data, [1, 2, 3, 4]);
}

#[test]
fn chunks_keep_first_header_and_last_explicit_quiet_value() {
    let mut parser = Parser::default();
    assert_eq!(apc(&mut parser, "f=24,s=1,v=2,i=7,q=2,m=1;AQID"), None);
    let result = apc(&mut parser, "m=0,q=0;BAUG").unwrap().unwrap();
    assert_eq!(result.control.image_id, 7);
    assert_eq!(result.control.quiet, 0);
    assert_eq!(result.data, [1, 2, 3, 4, 5, 6]);
}

#[test]
fn query_requires_an_image_id_and_valid_pixels() {
    for (body, error) in [
        ("a=q,f=24,s=1,v=1;AQID", GraphicsError::MissingImageId),
        ("a=q,f=24,s=1,v=1,i=1;AQ==", GraphicsError::WrongDataLength),
    ] {
        assert_eq!(apc(&mut Parser::default(), body), Some(Err(error)));
    }
    assert!(
        apc(&mut Parser::default(), "a=q,f=24,s=1,v=1,i=1;AQID")
            .unwrap()
            .is_ok()
    );
}

#[test]
fn forbidden_media_abort_a_partial_transfer() {
    for medium in ['f', 't', 's'] {
        let mut parser = Parser::default();
        assert_eq!(apc(&mut parser, "f=24,s=1,v=2,m=1;AQID"), None);
        assert_eq!(
            apc(&mut parser, &format!("m=0,t={medium};AAAA")),
            Some(Err(GraphicsError::UnsupportedMedium(medium)))
        );
        assert_eq!(
            apc(&mut parser, "m=0;BAUG"),
            Some(Err(GraphicsError::MissingDimensions))
        );
    }
}

#[test]
fn invalid_fields_and_base64_are_rejected() {
    for (body, error) in [
        ("s=1,s=1", GraphicsError::DuplicateKey('s')),
        ("v=", GraphicsError::InvalidControl),
        ("o=z", GraphicsError::UnsupportedKey('o')),
        ("a=d", GraphicsError::InvalidValue('a')),
        ("q=3", GraphicsError::InvalidValue('q')),
        ("f=24,s=1,v=1;xyz!", GraphicsError::InvalidBase64),
        ("f=24,s=1,v=1,m=1;AQ==", GraphicsError::InvalidBase64),
    ] {
        assert_eq!(
            apc(&mut Parser::default(), body),
            Some(Err(error)),
            "{body}"
        );
    }
}

#[test]
fn invalid_or_oversized_png_header_is_rejected_without_decoding_pixels() {
    let mut header = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x10\x01\0\0\0\x01".to_vec();
    header.extend([0; 9]);
    let oversized = format!("f=100;{}", STANDARD.encode(header));
    assert_eq!(
        apc(&mut Parser::default(), &oversized),
        Some(Err(GraphicsError::DimensionsOutOfRange))
    );
    assert_eq!(
        apc(&mut Parser::default(), "f=100;AAAA"),
        Some(Err(GraphicsError::InvalidPngHeader))
    );
}

#[test]
fn dimensions_are_limited_independently_on_both_axes() {
    for dimensions in ["s=4097,v=1", "s=1,v=4097", "s=0,v=1"] {
        assert_eq!(
            apc(&mut Parser::default(), &format!("{dimensions};AAAA")),
            Some(Err(GraphicsError::DimensionsOutOfRange))
        );
    }
}

#[test]
fn chunks_exceeding_raw_pixel_size_are_rejected_before_completion() {
    let mut parser = Parser::default();
    assert_eq!(
        apc(&mut parser, "f=24,s=1,v=1,m=1;AQIDBAUG"),
        Some(Err(GraphicsError::WrongDataLength))
    );
}

#[test]
fn payload_limit_and_cancellation_reset_the_stream() {
    let mut parser = Parser::default();
    let oversized = format!("f=100;{}", "A".repeat(MAX_CHUNK_PAYLOAD + 4));
    assert_eq!(
        apc(&mut parser, &oversized),
        Some(Err(GraphicsError::ChunkTooLarge))
    );
    assert_eq!(apc(&mut parser, "f=24,s=1,v=2,m=1;AQID"), None);
    let events: Vec<_> = b"\x1b_Gm=0;BA\x18"
        .iter()
        .filter_map(|&byte| parser.advance(byte))
        .collect();
    assert_eq!(events, [Err(GraphicsError::Interrupted)]);
    assert!(apc(&mut parser, "f=24,s=1,v=1;AQID").unwrap().is_ok());
}

#[test]
fn scanner_ignores_non_kitty_apc_and_recovers_after_interruption() {
    let mut parser = Parser::default();
    let events: Vec<_> = b"text\x1b_Xignored\x1b\\\x1b_Gbad\x1b_Gf=24,s=1,v=1;AQID\x1b\\"
        .iter()
        .filter_map(|&byte| parser.advance(byte))
        .collect();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0], Err(GraphicsError::Interrupted));
    assert_eq!(events[1].as_ref().unwrap().data, [1, 2, 3]);
}
