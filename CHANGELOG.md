# Changelog

This is the changelog for [cargo-msrv](https://github.com/foresterre/cargo-msrv), a tool and cargo plugin, which can be
used to find the Minimum Supported Rust Version (MSRV) of your projects.
This changelog is aimed at users, and only contains user-relevant changes.

If you found an issue, have a suggestion or want to provide feedback or insights, please feel free to open an issue on
the [issue tracker](https://github.com/foresterre/cargo-msrv/issues), or open a topic in
the [discussions section](https://github.com/foresterre/cargo-msrv/discussions).

## Unreleased

### Added

* Added `--use-minor-channels` to the `find` subcommand, which checks and reports floating Rust channels such as `1.91` instead of exact patch releases.
* Added the `bundled` release source, which uses a release index bundled with `cargo-msrv`
* Added `bundled unless outdated` release source which also uses the release index bundled with `cargo-msrv`, but falls back to fetching from a newer release source if the age of the bundled index is too old (defaults to 42 days)
* Added `github` release source, which fetches the known set of Rust versions from Rust's GitHub releases page
* Include the bundled release index by default (so there is a source to fall back to if no other release source cargo feature is enabled)
* Properly support Cargo workspaces for `cargo msrv find`, `verify`, `show`, `set` and `list` (excluding custom check command)
* Added `cargo msrv set --workspace-msrv`, which sets the MSRV in the `workspace.package` table of the workspace root of the Cargo manifest
* Subcommand results now report the package they belong to
* Added a hidden `cargo-msrv completions <SHELL>` subcommand which prints shell completions for `cargo-msrv` to stdout
* Added the `context_finalized` event, which reports information about the context (i.e. the resolved config and environment values) `cargo-msrv` is running with
* Add `--highlight` to `cargo msrv list`, which inverts the background and foreground colors of the as CLI options provided package names

### Changed

* ⚠️ Breaking change (Rust API): `cargo_msrv::Find::run` returns `MSRV` on success instead of `semver::Version`.
  `cargo_msrv::Compatibility::version()` and `Toolchain::version()` on reporter events now return `&version_number::Version`.
* ⚠️ Breaking change (Rust API): `cargo_msrv::search_method::FindMinimalSupportedRustVersion::find_toolchain` takes `&[version_number::Version]` instead of `&[RustRelease<Stable>]`.
* ⚠️ Breaking change (Rust API): Replace `RustReleasesContext::consider_patch_releases` with `FindContext::candidate_mode`.
  Set `use_minor_channels: false` in existing `cargo_msrv::cli::FindOpts` literals, and handle `PatchBoundWithMinorChannels` when matching the context error exhaustively.
* Updated `rust-releases` to `0.34.0`
* If toolchain target information is available from the selected rust-releases index, `cargo-msrv` will now only include toolchains which have the provided target (defaults to the host) and components
* The `--workspace`, `--package` and `--exclude` flags are now given after the subcommand, like cargo does (`cargo msrv find --package a`), and are accepted by `find`, `verify`, `show`, `set` and `list`
* `cargo msrv find --write-toolchain-file` now writes the toolchain file to the workspace root
* `cargo msrv find --ignore-lockfile` and `cargo msrv verify --ignore-lockfile` now move the workspace's lockfile
* `cargo msrv set` and `cargo msrv find --write-msrv` no longer overwrite a `rust-version` which is inherited from the workspace
* Invalid workspace flags outside a Cargo project are now reported as errors
* A Cargo project for which `cargo metadata` fails is now reported as an error, instead of being treated as a project without Cargo
* The `changelog` release index source is now a conditional compilation 'features' flag
* Rust versions now reject leading zeros, e.g. `1.05`, like Cargo
* The `package.metadata.msrv` key which can be used as a fallback for Rust versions where the `package.rust-version` isn't available yet now only accept full (three component) or short (two component) versions, like `rust-version`

### Fixed

* The `sha_short` build metadata is now reported again by the `meta` event
* Fix issue where `cargo-msrv find` could no longer be used outside a Cargo project, unless `--min` was provided (must still be runnable via `rustup run`)
* The `edition` field inherited from `workspace.package` is now used to limit the search space of `cargo msrv find`
* Implemented work-around and when not possible, better error messaging, for workspace resolution with old (<1.71) `cargo metadata` command invocations, which would previously cause `cargo-msrv` to panic when figuring out the type of project (i.e. cargo or bare)

### Removed

* ⚠️ Breaking change: Removed `selected_packages` event. Use the `project.packages` field on `context_finalized` instead.

### Security

* Updated `webpki-roots` to `1.0.10` resolving `RUSTSEC-2026-0381` and `CVE-2026-111943`
* Updated `rustls-webpki` to `0.103.16`, resolving `RUSTSEC-2026-0382` and `CVE-2026-111943`
* Updated `tokio` to `1.54.1` resolving `RUSTSEC-2026-0384`
* Updated `rust-releases` to `0.34.2` to fix `RUSTSEC-2026-0385` and `RUSTSEC-2026-0387`

## 0.19.6 - 2026-10-22

### Security

* Updated `rustls-webpki` to `0.103.16`, resolving `RUSTSEC-2026-0382` and `CVE-2026-111943`
* Updated `time` to `0.3.47` resolving `RUSTSEC-2026-0009`

## 0.19.5 - 2026-10-21

### Fixed

#### Infra

* Fix release pipeline for binaries (`cargo-about` now requires the non-default `cli` feature)

## 0.19.4 - 2026-10-21

### Security

* Updated `webpki-roots` to `v1.0.10` resolving `RUSTSEC-2026-0381` and `CVE-2026-111943` (NB: Update to `cargo-msrv v0.20.0-beta.4` or later to resolve all known dependency vulnerabilities at time of writing)

## 0.19.3 - 2026-03-25

### Fixed

* Updated `rust-releases` to `0.32.0` to resolve security advisories `GHSA-394x-vwmw-crm3`, `GHSA-9f94-5g5w-gf6r`, `GHSA-pwjx-qhcg-rvj4`

## 0.19.2 - 2026-03-07

### Fixed

* Updated `rust-releases` to `0.31.0` to resolve security advisories `GHSA-hfpc-8r3f-gw53`, `GHSA-vw5v-4f2q-w9xf` and `GHSA-65p9-r9h6-22vj` related to the transitive `aws-lc` dependency

## 0.19.1 - 2026-03-01

### Fixed

#### Infra

* Fix license generation in pipeline

## 0.19.0 - 2026-03-01

### Added

* Added `--skip-unavailable-toolchains` which treats a Rust version as incompatible when a toolchain failed to install or was otherwise unavailable
* Add color to cli help output

### Changed

* Restore lockfile when moved by `--ignore-lockfile`, after a user interrupts the process
* Deindented help text

### Fixed

#### Infra

* Fix missing rustup dependency in docker image

## 0.18.4 - 2025-03-28

### Changed

* Improve compatibility of path canonicalization on Windows

## 0.18.3 - 2025-03-12

### Fixed

#### Infra

* Attempt to fix release pipeline for all binaries (license generation step failed)

## 0.18.2 - 2025-03-12

### Security

* Update transitive dependency `ring` to `>= 0.17.12` (Resolves RUSTSEC-2025-0009, `cargo-msrv` is unlikely to be
  affected)

## 0.18.1 - 2025-02-18

### Fixed

#### Infra

* Fix release pipeline for `x86_64-unknown-linux-gnu` and `x86_64-unknown-linux-musl` binaries

## 0.18.0 - 2025-02-17

### Added

* Fetching the rust-releases index now attempts to set proxy settings detected from the environment (HTTP_PROXY)

## 0.17.1 - 2024-11-24

### Fixed

#### Infra

* Fix release pipeline for binaries

## 0.17.0 - 2024-11-21

### Added

* Rust edition 2024 can now be detected

## 0.16.3 - 2024-11-11

### Added

* Added `--workspace`, `--all`, `--package` and `--exclude` CLI options for package selection when in a Cargo project
  (currently, limitations apply to support for Cargo workspaces)
* `cargo msrv find --write-msrv` is now aliased by `cargo msrv find --set`, which is consistent in terminology with
  `cargo msrv set`

### Changed

* Toolchains installed with `rustup install` now use the `--no-self-update` flag

## 0.16.2 - 2024-10-10

### Fixed

#### Infra

* Fix release pipeline for `x86_64-unknown-linux-musl` binaries

## 0.16.1 - 2024-10-09

### Added

#### Infra

* Build and release `x86_64-unknown-linux-musl` binaries

## 0.16.0 - 2024-10-09

### Added

* **Added `cargo msrv find` subcommand to determine the MSRV (this subcommand was moved from the top level `cargo msrv`
  command to its own subcommand)**
* Added options `--ignore-lockfile`,  `--no-check-feedback`, `--target`, `--component`, `--features`, `--all-features`,
  `--no-default-features` and the last argument "custom compatibility check command", which were previously available
  from the top level `cargo msrv` command to the `cargo msrv verify` subcommand.
* Subcommand `cargo msrv verify` now supports setting a custom Rust version via the `--rust-version <VERSION>` argument,
  which can be used to check for a crate's compatibility against a specific Rust version.
* Added flag `--write-msrv` to cargo msrv (find), which upon finding the MSRV writes its value to the Cargo manifest.
* Added option to refer to a specific crate using its Cargo manifest (with `--manifest-path`) instead of its path (
  with `--path`)
* Added a 'minimal' output option intended for machine-readable use when full json output is undesirable.
* Added `--features` option, `--all-features` flag and `--no-default-features` flag, which are forwarded to the default
  compatibility check command
* Added `--component` option, which can be used to run cargo msrv find or verify with one or more Rust toolchain
  components.
* `cargo msrv verify` now supports
  Cargo [workspace inheritance](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-package-table), and will
  now correctly inherit the MSRV (i.e. `package.rust-version`) defined by a workspace

### Changed

* CLI options are now grouped.
* Option `--min <version>` now also accepts two component semver `major.minor` versions, in addition to full three
  component (strict) SemVer versions, and edition specifiers like "2015", "2018" and "2021".
* Option `--max <version>` now also accepts two component semver `major.minor` versions, in addition to full three
  component (strict) SemVer versions.
* The rust-releases index is now only fetched for subcommands which depend on it.
* Renamed `--toolchain-file` to `--write-toolchain-file` to emphasise that the toolchain-file is an output.
* Subcommand `cargo msrv set` will now default to writing a regular TOML table for the metadata MSRV fallback value,
  instead of an inline table.
* The rust-toolchain file will now be overwritten if a rust-toolchain file was already present.
* Updated user output formatting to be more consistent between output formats.
* `cargo-msrv` now requires paths to be UTF-8.
* `--write-msrv` now writes two, instead of three component version numbers.

#### Infra

* Changed release artifact name of `cargo-msrv` packages on Github, such that they can be installed
  with `cargo-binstall` out of the box.

### Fixed

* Subcommand `cargo msrv set` will now return an error when the Cargo manifest solely consists of a virtual workspace.
* The program will no longer return an unformatted message when a command failed and the output format was set to json.
* Fix issue where reading the fallback MSRV from a TOML inline table was not possible.
* Fix an index out-of-bounds panic which occurred if the filtered Rust releases search space was empty.
* Use compilation target instead of build machine target for MSRV checks.
* Fix issue where `--manifest-path Cargo.toml` would yield an empty manifest path.
* Supply provided components to `verify` subcommand.
* The CLI arguments `--target` and `--component` were previously inadvertently ignored when provided
  to `cargo msrv verify`.
* Fixed issue where some errors were not being reported (e.g. `cargo msrv verify` did not print an error if it wasn't
  possible to resolve the MSRV to check against).

### Removed

* Removed deprecated option `cargo msrv --verify`. Use `cargo msrv verify` instead.
* Removed option to disable filtering the Rust releases search space by the Rust edition in from the Cargo
  manifest, `--no-read-min-edition`.
* Moved the top level `cargo msrv` "find the MSRV" action to the `cargo msrv find` subcommand, which removed several
  options and flags from the top level command which had previously no effect on other subcommands.

## 0.15.1 - 2022-02-24

In this release a license generation step was fixed, which caused the automated binary builds to fail.
In addition, a Cargo feature toggle was added which adds a feature gate for the rust-dist release source of
the rust-releases crate. This allows people who build from source to build cargo-msrv without the default
features (i.e. without rust-dist), which reduces build time and binary size.

This release does not contain user-facing changes, hence the lack of changelog entries for this version.

## 0.15.0 - 2022-02-23

### Added

* Flag `--no-user-output` which disables user output.
* Subcommand `cargo msrv set`, which can be used to write a given MSRV to the Cargo manifest.

### Changed

* ⚠️ Breaking change: Changed default cargo-msrv (find) check command from `cargo check --all` to `cargo check`.
    * To revert to the old behaviour, run cargo-msrv with the following custom check
      command: `cargo msrv -- cargo check --all`.

### Removed

* ⚠️ Breaking change: Value `void` was removed as a valid format for the `--output-format` option.

## 0.14.2 - 2022-02-09

* Fixed: Unable to set a custom check command when calling the cargo-msrv verify subcommand.

## 0.14.1 - 2022-02-02

* Fixed: Regression in the new bisection implementation introduced in v0.14.0, where the algorithm would stop one step
  too early.

## 0.14.0 - 2022-01-30

* Added: Verify as a subcommand
* Deprecated: Deprecated the `cargo msrv --verify` flag in favour of the `cargo msrv verify` subcommand.
* Changed: Changed terminology from 'Determine MSRV' to 'Find MSRV' for top level cargo-msrv command.
* Added: Flag `--linear` to the top cargo-msrv command ('find msrv') to choose explicitly for the `linear` search
  strategy.
* Changed: The default search method is now `bisect` instead of `linear`. ⚠
* Added: Feedback messages printed after each check, allowing users to see why certain Rust versions are not compatible.
* Added: Flag `--no-check-feedback` which disables the feedback messages printed after each check.

## 0.13.0 - 2021-12-25

* Fixed: Help text of the list subcommand will now be shown correctly .
* Fixed: The json output of the list subcommand will now also report when it's done.
* Changed: Renamed list subcommand option "type" to "variant".
* Added: Subcommand "show" which shows the MSRV for the crate in your current working directory.
* Added: Logging to a file (default) or the stdout for developer information; can also be disabled entirely.
* Added: Output format option 'void', which disables user targeted output.
* Changed: `cargo-msrv` now exits with a non-zero exit code on failure.
* Changed: Clarify the reason when the program fails because of an IO error.
* Added: Book covering cargo-msrv topics, and its subcommands.
* Changed: Suggest `package.rust-version` is missing when MSRV can't be found in the Cargo manifest.
* Fixed: Return non-zero exit code when verify command fails.

## 0.12.0 - 2021-11-01

* Added subcommand `list` which lists the MSRV's of dependencies as specified by crate authors using the rust-version
  key.
* You can now also simply run cargo-msrv standalone, i.e. `cargo-msrv` instead of `cargo msrv`.

_Only list available as a subcommand. The determine-msrv and verify-msrv commands have not been ported to subcommands
yet,
but are planned to._

## 0.11.1 - 2021-10-28

This release is equal to `v0.11.0`, except that the automated 'release build and packaging' task was fixed.

## 0.11.0 - 2021-10-28

* Added `--release-source` which allows users to select a rust-releases source.
* A message is now shown to inform users when the index is being updated.
* Verify can now also read and use the `package.rust-version` MSRV key in the `Cargo.toml` manifest.
* When the `package.edition` is set, the first release supporting this edition will now be set as the minimum version.
  This behaviour can be disabled by providing the `--no-read-min-edition` flag.

## 0.10.0 - 2021-10-01

* Add option to specify an edition alias instead of a minimum version.

## 0.9.0 - 2021-09-06

* cargo-msrv will no longer try to install upcoming, but unreleased, Rust releases.

## 0.8.0 - 2021-07-30

* Renamed `--minimum` to `--min` while keeping the former as an alias.
* Renamed `--maximum` to `--max` while keeping the former as an alias.

## 0.7.0 - 2021-06-15

* Added command (`--verify`) to verify the MSRV, if defined with the 'package.metadata.msrv' key in the `Cargo.toml`.

## 0.6.0 - 2021-05-27

* Added option,`--output-format`, to output the status of the program in a machine-readable format to stdout.

## 0.5.0 - 2021-05-13

* Added flag `--ignore-lockfile` which addresses an issue where newer lockfiles could not be parsed by older toolchains.

## 0.4.0 - 2021-04-09

* Added option to only take the latest patch Release version into account, and make it the default.
* Added minimum and maximum release version options, which can be used to restrict the range of version to be checked.
* Change default check command to `cargo check -all` (was `cargo build --all`).
* Add option to output a `rust-toolchain` file.
* Add option to use a binary search instead of a linear search to find the MSRV.

## 0.3.1 - 2021-03-09

* Update deprecated dependency.
* Add repository to `Cargo.toml`.

## 0.3.0 - 2021-03-09

* Replace guessing Rust release version numbers with fetching an actual index.
* Make the terminal UI friendlier by replacing the log and wall of text with a progress bar and updating state.

## 0.2.1

* Fix bug where no output was shown to the user by default.
* Increased own crate MSRV from `1.40.0` to `1.42.0`.

## 0.2.0

* Replace `reqwest` http client with a smaller http client.
* Inform a user about sub-tasks such as installing a toolchain or running a check.
* Replace progress bar with logging based output.
* Increase own crate MSRV from `1.34.0` to `1.40.0`.
* Install rust targets with the `minimal` rustup profile.

## 0.1.0

* Rust release channel manifest will now be re-fetched (expiry date of 1 day)
* Added support for custom rustup run commands; defaults to `cargo build --all`.
* Added support for custom toolchain targets.
* Added a spinner to show progression.

## 0.0.0

* This was the initial `cargo-msrv` release.
