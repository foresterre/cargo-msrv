use crate::cli::rust_releases_opts::EditionOrVersion;
use crate::cli::{CargoMsrvOpts, SubCommand};
use crate::context::make_environment_ctx;
use cargo_msrv_context::context::error::{Error, TResult};
use cargo_msrv_context::{FindCandidateMode, FindContext, SearchMethod};
use std::convert::{TryFrom, TryInto};
use version_number::Version;

impl TryFrom<CargoMsrvOpts> for FindContext {
    type Error = Error;

    fn try_from(opts: CargoMsrvOpts) -> TResult<Self> {
        let CargoMsrvOpts {
            shared_opts,
            subcommand,
        } = opts;

        let find_opts = match subcommand {
            SubCommand::Find(opts) => opts,
            _ => unreachable!("This should never happen. The subcommand is not `find`!"),
        };

        let candidate_mode = match (
            find_opts.use_minor_channels,
            find_opts.rust_releases_opts.include_all_patch_releases,
        ) {
            (false, false) => FindCandidateMode::default(),
            (false, true) => FindCandidateMode::AllPatches,
            (true, false) => FindCandidateMode::MinorChannel,
            (true, true) => {
                unreachable!("clap rejects --use-minor-channels with --include-all-patch-releases")
            }
        };
        if candidate_mode == FindCandidateMode::MinorChannel {
            if let Some(EditionOrVersion::Version(min)) = &find_opts.rust_releases_opts.min {
                validate_minor_bound("--min", min)?;
            }
            if let Some(max) = &find_opts.rust_releases_opts.max {
                validate_minor_bound("--max", max)?;
            }
        }

        let toolchain = find_opts.toolchain_opts.try_into()?;
        let environment = make_environment_ctx(&shared_opts, &find_opts.workspace)?;

        Ok(Self {
            search_method: if find_opts.linear {
                SearchMethod::Linear
            } else {
                SearchMethod::Bisect
            },
            candidate_mode,
            write_toolchain_file: find_opts.write_toolchain_file,
            ignore_lockfile: find_opts.ignore_lockfile,
            skip_unavailable_toolchains: find_opts.skip_unavailable_toolchains,
            no_check_feedback: find_opts.no_check_feedback,
            write_msrv: find_opts.write_msrv,
            rust_releases: find_opts.rust_releases_opts.into(),
            toolchain,
            check_cmd: find_opts.custom_check_opts.into(),
            environment,
        })
    }
}

fn validate_minor_bound(option: &'static str, version: &Version) -> TResult<()> {
    if version.patch().is_some() {
        return Err(Error::PatchBoundWithMinorChannels {
            option,
            version: version.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::CargoCli;

    fn context(args: &[&str]) -> TResult<FindContext> {
        let cli = CargoCli::parse_args(
            ["cargo", "msrv", "find"]
                .into_iter()
                .chain(args.iter().copied()),
        );
        FindContext::try_from(cli.to_cargo_msrv_cli().to_opts())
    }

    #[yare::parameterized(
        base = { &["--use-minor-channels", "--min", "1.90", "--max", "1.91"], FindCandidateMode::MinorChannel, "1.90", "1.91" },
        edition = { &["--use-minor-channels", "--minimum", "2021", "--maximum", "1.91"], FindCandidateMode::MinorChannel, "1.56.0", "1.91" },
        exact = { &["--min", "1.91.0", "--max", "1.91.1"], FindCandidateMode::LatestPatchPerMinor, "1.91.0", "1.91.1" },
        all_patches = { &["--include-all-patch-releases", "--min", "1.91.0", "--max", "1.91.1"], FindCandidateMode::AllPatches, "1.91.0", "1.91.1" },
    )]
    fn resolves_mode_and_bounds(args: &[&str], mode: FindCandidateMode, min: &str, max: &str) {
        let ctx = context(args).unwrap();
        assert_eq!(ctx.candidate_mode, mode);
        assert_eq!(
            ctx.rust_releases.minimum_rust_version.unwrap().to_string(),
            min
        );
        assert_eq!(
            ctx.rust_releases.maximum_rust_version.unwrap().to_string(),
            max
        );
    }
}
