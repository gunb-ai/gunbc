//! THE DISCRIMINATING RED for `node://compiler-identity-from-sources`, recorded against main.
//!
//! On main `v1_compiler::closure_identity::transform_content_digest` derives the compiler's identity
//! by reading `/proc/self/exe` and hashing those bytes. So the identity IS the running image's
//! content digest, and three things follow that the ticket's controls forbid:
//!
//!   * two builds from identical causal sources do NOT share one identity, because the image embeds
//!     the checkout's commit (`GUNBC_BUILD_IDENTITY`, stamped by `src/v1/stage0/build.rs`) — a
//!     corpus-only commit re-keys every module that consumes it;
//!   * the identity moves when a causal source moves only through its downstream effect on the image;
//!   * a file outside the read set DOES move it, arriving as a commit.
//!
//! This asserts the property the fix establishes and main must fail: the identity is not the image's
//! digest. It lives on the probe branch `red-control/compiler-identity-from-sources` against main's
//! own `closure_identity`, and it names no API the fix adds — so the red is a behaviour, not a
//! missing symbol.

use v1_compiler::closure_identity::transform_content_digest;

/// The seed's `Hash` wire form: FNV-1a 64, rendered as 16 lower-case hex digits.
fn fnv1a64(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn running_image_digest() -> String {
    let exe = if cfg!(target_os = "linux") {
        std::path::PathBuf::from("/proc/self/exe")
    } else {
        std::env::current_exe().expect("the running image is locatable")
    };
    let bytes = std::fs::read(&exe).expect("the running image is readable");
    fnv1a64(&bytes)
}

#[test]
fn the_compiler_identity_is_not_the_running_images_content_digest() {
    let identity = transform_content_digest();
    let image = running_image_digest();
    println!("[compiler-identity-red] identity={identity} image_digest={image}");
    assert_ne!(
        identity, image,
        "the compiler identity IS the running image's content digest, so it is not derived from the \
         compiler's read set and toolchain inputs: it moves with the commit the image embeds (a \
         corpus-only commit re-keys every consumer) and two builds of one cause set cannot share it"
    );
}
