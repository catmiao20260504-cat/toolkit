use wx_encoding::*;

#[test]
fn json_escapes() {
    assert_eq!(json(b"a\"/\n\x07"), b"a\\\"\\/\\n\\u0007");
    assert_eq!(json("\u{1F600}".as_bytes()), b"\\uD83D\\uDE00");
    assert_eq!(json(b"\xE4\xB8"), b"\\u001A\\u001A");
}

// Mirrors current C behaviour; update if upstream changes it.
#[test]
fn json_matches_c_on_overlong() {
    assert_eq!(json(b"\xC0\x80"), b"\\u0000");
    assert_eq!(json(b"\xED\xA0\x80"), b"\\uD800");
}

#[test]
fn xml_and_uri() {
    assert_eq!(xml(b"<\"'>", true, false), b"&lt;&quot;&apos;&gt;");
    assert_eq!(uri(b"a b/"), b"a%20b%2F");
    assert_eq!(unuri(b"a%20b%2"), b"a b%2");
}
