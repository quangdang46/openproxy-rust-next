//! Typed unit tests for the OAuth constants helpers.

use oauth_constants::{
    OAuthPlatform, assert_valid_aws_region, oauth_client_metadata,
};

#[test]
fn metadata_has_fixed_fields_and_valid_platform() {
    let m = oauth_client_metadata().unwrap();
    assert_eq!(m.ide_type, 9);
    assert_eq!(m.plugin_type, 2);
    // Whatever the host, the platform must be a defined enum member.
    assert!(matches!(
        m.platform,
        OAuthPlatform::Unknown
            | OAuthPlatform::MacX64
            | OAuthPlatform::MacArm64
            | OAuthPlatform::Linux
            | OAuthPlatform::LinuxArm64
            | OAuthPlatform::Windows
    ));
    // The code round-trips through from_code via the public surface.
    assert_eq!(m.platform.code(), m.platform as i64);
}

#[test]
fn valid_regions_pass_through() {
    for region in [
        "us-east-1",
        "eu-west-2",
        "ap-southeast-10",
        "cn-north-1",
        "xx-y-9",
    ] {
        assert_eq!(assert_valid_aws_region(region).unwrap(), region);
    }
}

#[test]
fn invalid_regions_error() {
    for region in [
        "",
        "us",
        "US-EAST-1",      // uppercase
        "us-east-1 ",    // trailing space
        " us-east-1",    // leading space
        "us--1",         // empty middle label
        "u-east-1",      // one-letter first label
        "us-east-100",   // three digits
        "us-gov-west-1", // second dash: [a-z]+ cannot span it
        "us-east-1\n",   // newline
        "us_east_1",     // wrong separators
        "1s-east-1",     // digit in label
    ] {
        assert_eq!(
            assert_valid_aws_region(region).unwrap_err(),
            "Invalid region",
            "region {region:?}"
        );
    }
}
