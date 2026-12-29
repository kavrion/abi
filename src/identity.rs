//! Neutral kernel identity strings.
//!
//! These constants describe the Kavrion product and release. The optional
//! `abi-linux` personality adds the Linux `SYSNAME` required by glibc,
//! systemd and Arch userland tools while preserving this product identity.

/// Public product name.
pub const PRODUCT: &str = "Kavrion";
/// Product version taken from the crate package version.
pub const PRODUCT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Release string: product version with the Kavrion suffix.
pub const RELEASE: &str = concat!(env!("CARGO_PKG_VERSION"), "-kavrion");
/// Version string.
pub const VERSION: &str = concat!("#1 Kavrion ", env!("CARGO_PKG_VERSION"));
/// Machine architecture.
pub const MACHINE: &str = "x86_64";
/// Version report line used by procfs.
pub const VERSION_LINE: &str = concat!(
    "Kavrion version ",
    env!("CARGO_PKG_VERSION"),
    "-kavrion (Kavrion) #1 Kavrion ",
    env!("CARGO_PKG_VERSION")
);
/// Release sysctl value (without the trailing newline).
pub const OS_RELEASE: &str = RELEASE;
/// Version sysctl value (without the trailing newline).
pub const VERSION_SYSCTL: &str = VERSION;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_names_kavrion() {
        assert_eq!(PRODUCT, "Kavrion");
        assert!(RELEASE.ends_with("-kavrion"));
        assert!(RELEASE.starts_with(PRODUCT_VERSION));
        assert!(VERSION.contains(PRODUCT));
        assert!(VERSION_LINE.starts_with("Kavrion version "));
        assert!(VERSION_LINE.contains(RELEASE));
        assert_eq!(OS_RELEASE, RELEASE);
        assert_eq!(VERSION_SYSCTL, VERSION);
    }
}
