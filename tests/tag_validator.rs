#![cfg(feature = "deserialize")]

use std::io::Cursor;

use serde::de::IgnoredAny;
use serde_saphyr::granit_parser::Tag;
use serde_saphyr::{Options, UserMessageFormatter};

const TAGGED_YAML: &str = "foo: !reference [.bar, script]\n";

fn reject_reference(tag: &Tag) -> Result<(), String> {
    if tag.to_string() == "!reference" {
        Err(format!(
            "could not determine a constructor for the tag '{tag}'"
        ))
    } else {
        Ok(())
    }
}

fn options() -> Options {
    serde_saphyr::options! {
        with_snippet: false,
    }
    .with_tag_validator(reject_reference)
}

#[test]
fn validator_rejects_explicit_tag_at_tag_location() {
    let error = serde_saphyr::from_str_with_options::<IgnoredAny>(TAGGED_YAML, options())
        .expect_err("the explicit tag should be rejected");

    assert_eq!(
        (
            error.render_with_formatter(&UserMessageFormatter),
            error
                .location()
                .map(|location| (location.line(), location.column())),
        ),
        (
            "could not determine a constructor for the tag '!reference' at line 1, column 6"
                .to_owned(),
            Some((1, 6)),
        )
    );
}

#[test]
fn default_options_continue_to_accept_explicit_tags() {
    assert!(serde_saphyr::from_str::<IgnoredAny>(TAGGED_YAML).is_ok());
}

#[test]
fn validator_applies_to_reader_inputs() {
    let error = serde_saphyr::from_reader_with_options::<_, IgnoredAny>(
        Cursor::new(TAGGED_YAML.as_bytes()),
        options(),
    )
    .expect_err("the explicit tag should be rejected");

    assert_eq!(
        error
            .location()
            .map(|location| (location.line(), location.column())),
        Some((1, 6))
    );
}
