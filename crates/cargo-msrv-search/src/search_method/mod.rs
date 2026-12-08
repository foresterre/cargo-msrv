pub use {bisect::Bisect, linear::Linear};

use crate::TResult;
use crate::msrv::MinimumSupportedRustVersion;
use cargo_msrv_reporter::Reporter;
use version_number::Version;

/// Use a bisection method to find the MSRV. By using a binary search, we halve our search space each
/// step, making this an efficient search function.
pub mod bisect;
/// Find the MSRV by stepping through the most-recent to least-recent version, one-by-one. This is
/// not very efficient, but is useful as a baseline, or if you're certain the MSRV is very close to
/// the head.
pub mod linear;

// The search space's type is `Version` instead of a `RustRelease` in order to
// support both minor channels and exact point releases.
// Co-opting `RustRelease` to represent a minor channel is inappropriate because
// it misconstrues the semantics of the type.
pub trait FindMinimalSupportedRustVersion {
    /// Method to find the minimum capable toolchain.
    ///
    /// The search space must be ordered from most to least recent.
    ///
    /// This method returns TODO desc error variants, success case
    fn find_toolchain(
        &self,
        search_space: &[Version],
        reporter: &impl Reporter,
    ) -> TResult<MinimumSupportedRustVersion>;
}
