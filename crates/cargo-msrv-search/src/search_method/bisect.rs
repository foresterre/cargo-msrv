use bisector::{Bisector, ConvergeTo, Indices, Step};

use crate::TResult;
use crate::compatibility::IsCompatible;
use crate::error::NoToolchainsToTryError;
use crate::msrv::MinimumSupportedRustVersion;
use crate::outcome::{Compatibility, Compatible, Incompatible};
use crate::search_method::FindMinimalSupportedRustVersion;
use cargo_msrv_context::{SearchMethod, ToolchainContext};
use cargo_msrv_reporter::Reporter;
use cargo_msrv_reporter::event::{FindMsrv, Progress};
use cargo_msrv_rust_releases::{RustRelease, Stable};
use cargo_msrv_types::Toolchain;
use version_number::Version;

pub struct Bisect<'runner, 'ctx, R: IsCompatible> {
    runner: &'runner R,
    toolchain_ctx: &'ctx ToolchainContext,
}

impl<'runner, 'ctx, R: IsCompatible> Bisect<'runner, 'ctx, R> {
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
    ) -> TResult<ConvergeTo<Incompatible, Compatible>> {
        let toolchain = self.toolchain_for(release);

        match self.runner.is_compatible(&toolchain) {
            Ok(outcome) => match outcome {
                Compatibility::Compatible(outcome) => Ok(ConvergeTo::Right(outcome)),
                Compatibility::Incompatible(outcome) => Ok(ConvergeTo::Left(outcome)),
            },
            Err(err) => Err(err),
        }
    }

    fn show_progress(
        iteration: u64,
        total: u64,
        indices: Indices,
        reporter: &impl Reporter,
    ) -> TResult<()> {
        let current = indices.middle() as u64;

        reporter.report_event(Progress::new(current, total, iteration))?;

        Ok(())
    }
}

impl<R: IsCompatible> FindMinimalSupportedRustVersion for Bisect<'_, '_, R> {
    fn find_toolchain(
        &self,
        search_space: &[RustRelease<Stable>],
        reporter: &impl Reporter,
    ) -> TResult<MinimumSupportedRustVersion> {
        info!(?search_space);

        reporter.run_scoped_event(FindMsrv::new(SearchMethod::Bisect), || {
            let searcher = Bisector::new(search_space);

            let total = search_space.len() as u64;
            let mut iteration = 0_u64;
            let mut indices = Indices::try_from_bisector(&searcher)
                .map_err(|_| NoToolchainsToTryError::new_empty())?;

            let mut last_compatible_index = None;

            while let Step {
                indices: next_indices,
                result: Some(step),
            } = searcher.try_bisect(|release| self.run_check(release, reporter), indices)?
            {
                iteration += 1;

                info!(?indices, ?next_indices);

                Self::show_progress(iteration, total, indices, reporter)?;

                match step {
                    ConvergeTo::Left(_outcome) => {}
                    ConvergeTo::Right(_outcome) => {
                        last_compatible_index = Some(indices);
                    }
                }

                indices = next_indices;
            }

            let msrv = last_compatible_index.map(|i| self.toolchain_for(&search_space[i.middle()]));

            Ok(MinimumSupportedRustVersion::from_option(msrv))
        })
    }
}

#[cfg(test)]
mod tests {
    use cargo_msrv_rust_releases::{RustRelease, Stable};

    use crate::compatibility::TestRunner;
    use crate::search_method::FindMinimalSupportedRustVersion;
    use cargo_msrv_context::ToolchainContext;
    use cargo_msrv_reporter::TestReporterWrapper;

    use super::Bisect;
    use version_number::Version;

    #[yare::parameterized(
        regression288_search_space_of_3_all_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 1), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 1), None, []),
            ], &[
                Version::new_full_version(1, 58, 1),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 1),
            ],
            Version::new_full_version(1, 56, 1)
        },
        one_option = {
            &[
                RustRelease::new(Stable::new(1, 56, 1), None, []),
            ],
            &[
                Version::new_full_version(1, 56, 1)
            ],
            Version::new_full_version(1, 56, 1)
        },
        search_space_of_3_most_recent_two_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
            ],
            &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
            ],
            Version::new_full_version(1, 57, 0)
        },
        search_space_of_3_most_recent_one_succeeds = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
            ],
            &[
                Version::new_full_version(1, 58, 0),
            ],
            Version::new_full_version(1, 58, 0)
        },

        search_space_of_2_all_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
            ],
            Version::new_full_version(1, 57, 0)
        },
        search_space_of_2_most_recent_one_succeeds = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
            ],
            Version::new_full_version(1, 58, 0)
        },
        search_space_of_4_all_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 0),
                Version::new_full_version(1, 55, 0),
            ],
            Version::new_full_version(1, 55, 0)
        },
        search_space_of_4_most_recent_three_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 0),
            ],
            Version::new_full_version(1, 56, 0)
        },
        search_space_of_4_most_recent_two_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
            ],
            Version::new_full_version(1, 57, 0)
        },
        search_space_of_4_most_recent_one_succeeds = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
            ],
            Version::new_full_version(1, 58, 0)
        },
        search_space_of_5_all_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
                RustRelease::new(Stable::new(1, 54, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 0),
                Version::new_full_version(1, 55, 0),
                Version::new_full_version(1, 54, 0),
            ],
            Version::new_full_version(1, 54, 0)
        },
        search_space_of_5_most_recent_four_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
                RustRelease::new(Stable::new(1, 54, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 0),
                Version::new_full_version(1, 55, 0),
            ],
            Version::new_full_version(1, 55, 0)
        },
        search_space_of_5_most_recent_three_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
                RustRelease::new(Stable::new(1, 54, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
                Version::new_full_version(1, 56, 0),
            ],
            Version::new_full_version(1, 56, 0)
        },
        search_space_of_5_most_recent_two_succeed = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
                RustRelease::new(Stable::new(1, 54, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
                Version::new_full_version(1, 57, 0),
            ],
            Version::new_full_version(1, 57, 0)
        },
        search_space_of_5_most_recent_one_succeeds = {
            &[
                RustRelease::new(Stable::new(1, 58, 0), None, []),
                RustRelease::new(Stable::new(1, 57, 0), None, []),
                RustRelease::new(Stable::new(1, 56, 0), None, []),
                RustRelease::new(Stable::new(1, 55, 0), None, []),
                RustRelease::new(Stable::new(1, 54, 0), None, []),
            ], &[
                Version::new_full_version(1, 58, 0),
            ],
            Version::new_full_version(1, 58, 0)
        },
    )]
    fn find_toolchain_with_bisect(
        search_space: &[RustRelease<Stable>],
        accept: &[Version],
        expected_msrv: Version,
    ) {
        let runner = TestRunner::with_ok("x", accept);
        let toolchain = ToolchainContext {
            host: "x",
            target: "x",
            components: &[],
        };
        let bisect = Bisect::new(&runner, &toolchain);

        let reporter = TestReporterWrapper::default();

        let result = bisect.find_toolchain(search_space, reporter.get()).unwrap();

        assert_eq!(result.unwrap_version(), expected_msrv);
    }
}
