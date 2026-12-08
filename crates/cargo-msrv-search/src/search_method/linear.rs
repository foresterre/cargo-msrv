use crate::TResult;
use crate::compatibility::IsCompatible;
use crate::error::NoToolchainsToTryError;
use crate::msrv::MinimumSupportedRustVersion;
use crate::outcome::Compatibility;
use crate::search_method::FindMinimalSupportedRustVersion;
use cargo_msrv_context::{SearchMethod, ToolchainContext};
use cargo_msrv_reporter::Reporter;
use cargo_msrv_reporter::event::{FindMsrv, Progress};
use cargo_msrv_rust_releases::{RustRelease, Stable};
use cargo_msrv_types::Toolchain;
use version_number::Version;

pub struct Linear<'runner, 'ctx, R: IsCompatible> {
    runner: &'runner R,
    toolchain_ctx: &'ctx ToolchainContext,
}

impl<'runner, 'ctx, R: IsCompatible> Linear<'runner, 'ctx, R> {
    pub fn new(runner: &'runner R, toolchain_ctx: &'ctx ToolchainContext) -> Self {
        Self {
            runner,
            toolchain_ctx,
        }
    }

    fn toolchain_for(&self, release: &RustRelease<Stable>) -> Toolchain {
        let v = release.version().version;
        Toolchain::new(
            Version::new_full_version(v.major(), v.minor(), v.patch()),
            self.toolchain_ctx.target,
            self.toolchain_ctx.components,
        )
    }

    fn run_check(
        &self,
        release: &RustRelease<Stable>,
        _reporter: &impl Reporter,
    ) -> TResult<Compatibility> {
        self.runner.is_compatible(&self.toolchain_for(release))
    }
}

impl<R: IsCompatible> FindMinimalSupportedRustVersion for Linear<'_, '_, R> {
    fn find_toolchain(
        &self,
        search_space: &[RustRelease<Stable>],
        reporter: &impl Reporter,
    ) -> TResult<MinimumSupportedRustVersion> {
        info!(?search_space);

        if search_space.is_empty() {
            return Err(NoToolchainsToTryError::new_empty().into());
        }

        reporter.run_scoped_event(FindMsrv::new(SearchMethod::Linear), || {
            let mut last_compatible_index = None;
            let total = search_space.len() as u64;

            for (i, release) in search_space.iter().enumerate() {
                let current = i as u64;
                reporter.report_event(Progress::new(current, total, current + 1))?;

                let outcome = self.run_check(release, reporter)?;

                match outcome {
                    Compatibility::Incompatible(_outcome) => {
                        break;
                    }
                    Compatibility::Compatible(_outcome) => {}
                }

                last_compatible_index = Some(i);
            }

            let msrv = last_compatible_index.map(|i| self.toolchain_for(&search_space[i]));

            Ok(MinimumSupportedRustVersion::from_option(msrv))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compatibility::TestRunner;
    use cargo_msrv_reporter::TestReporterWrapper;
    use cargo_msrv_rust_releases::ReleaseIndex;

    const NEWEST: Version = Version::new_full_version(1, 56, 0);
    const MIDDLE: Version = Version::new_full_version(1, 55, 0);
    const OLDEST: Version = Version::new_full_version(1, 54, 0);
    const EXACT: &[Version] = &[NEWEST, MIDDLE, OLDEST];

    #[yare::parameterized(
        none_supported = { EXACT, &[], None },
        all_supported = { EXACT, EXACT, Some(OLDEST) },
        most_recent_only = { EXACT, &[NEWEST], Some(NEWEST) },
        least_recent_only_expects_rust_backwards_compat = { EXACT, &[OLDEST], None },
        middle_one_only_expects_rust_backwards_compat = { EXACT, &[MIDDLE], None },
    )]
    fn find_toolchain_with_linear(
        search_space: &[Version],
        accepted: &[Version],
        expected: Option<Version>,
    ) {
        let reporter = TestReporterWrapper::default();
        let runner = TestRunner::with_ok("x", accepted);
        let toolchain = ToolchainContext {
            host: "x",
            target: "x",
            components: &[],
        };
        let index = ReleaseIndex::from_iter(search_space.iter().map(|v| {
            let release = Stable::new(
                v.major(),
                v.minor(),
                v.patch().expect("exact release fixture"),
            );
            RustRelease::new(release, None, [])
        }));
        let actual = Linear::new(&runner, &toolchain)
            .find_toolchain(&index.releases(), reporter.get())
            .unwrap();

        assert_eq!(
            actual,
            MinimumSupportedRustVersion::from_option(expected.map(|v| Toolchain::new(v, "x", &[])))
        );
    }
}
