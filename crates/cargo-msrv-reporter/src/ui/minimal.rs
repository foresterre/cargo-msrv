use crate::Event;
use crate::Message;
use crate::event::SubcommandResult;
use crate::io::SendWriter;
use cargo_msrv_context::SelectedPackage;
use std::io;
use std::io::{Stderr, Stdout};
#[cfg(test)]
use std::sync::MutexGuard;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use storyteller::EventHandler;

/// An output handler which reports just some minimal results.
///
/// It can be used when machine parsing is used, but parsing json would be too much work
/// or there is no desire for the extended output which can be found in the json output.
///
/// Ensure the success and failure writer are not locked at the same time.
#[derive(Debug)]
pub struct MinimalOutputHandler<S: SendWriter, F: SendWriter> {
    success_writer: Arc<Mutex<S>>,
    failure_writer: Arc<Mutex<F>>, // should we split the writer ??
    multiple_packages: AtomicBool,
}

#[cfg(test)]
impl<S: SendWriter, F: SendWriter> MinimalOutputHandler<S, F> {
    fn new(success_writer: S, failure_writer: F) -> Self {
        Self {
            success_writer: Arc::new(Mutex::new(success_writer)),
            failure_writer: Arc::new(Mutex::new(failure_writer)),
            multiple_packages: AtomicBool::new(false),
        }
    }
}

impl MinimalOutputHandler<Stdout, Stderr> {
    pub fn stderr() -> Self {
        Self {
            success_writer: Arc::new(Mutex::new(io::stdout())),
            failure_writer: Arc::new(Mutex::new(io::stderr())),
            multiple_packages: AtomicBool::new(false),
        }
    }
}

#[cfg(test)]
impl<S: SendWriter, F: SendWriter> MinimalOutputHandler<S, F> {
    fn inner_success_writer(&self) -> MutexGuard<'_, S> {
        self.success_writer
            .lock()
            .expect("Unable to lock success_writer")
    }

    fn inner_failure_writer(&self) -> MutexGuard<'_, F> {
        self.failure_writer
            .lock()
            .expect("Unable to lock failure_writer")
    }
}

impl<S: SendWriter, F: SendWriter> EventHandler for MinimalOutputHandler<S, F> {
    type Event = Event;

    fn handle(&self, event: Self::Event) {
        macro_rules! success_writeln {
            ($($arg:tt)*) => {{
                let mut writer = self.success_writer.lock().expect("Unable to lock success_writer");
                let _ = writeln!(&mut writer, $($arg)*);
            }};
        }

        macro_rules! failure_writeln {
            ($($arg:tt)*) => {{
                let mut writer = self.failure_writer.lock().expect("Unable to lock failure_writer");
                let _ = writeln!(&mut writer, $($arg)*);
            }};
        }

        if let Message::ContextFinalized(finalized) = event.message() {
            self.multiple_packages
                .store(finalized.packages().len() > 1, Ordering::SeqCst);
        }

        let prefix = |package: Option<&SelectedPackage>| match package {
            Some(package) if self.multiple_packages.load(Ordering::SeqCst) => {
                format!("{} ", package.name)
            }
            _ => String::new(),
        };

        if let Message::SubcommandResult(result) = event.message() {
            match result {
                SubcommandResult::Find(inner) => match inner.msrv() {
                    Some(v) => {
                        success_writeln!("{}{}", prefix(inner.package()), v)
                    }
                    None => failure_writeln!("{}{}", prefix(inner.package()), "none"),
                },
                SubcommandResult::List(_inner) => {
                    failure_writeln!("unsupported")
                }
                SubcommandResult::Set(inner) => {
                    success_writeln!("{}{}", prefix(inner.package()), inner.version())
                }
                SubcommandResult::Show(inner) => {
                    success_writeln!("{}{}", prefix(inner.package()), inner.version())
                }
                SubcommandResult::Verify(inner) if inner.is_compatible() => {
                    success_writeln!("{}true", prefix(inner.package()))
                }
                SubcommandResult::Verify(inner) /* if !inner.is_compatible() */ => {
                    failure_writeln!("{}false", prefix(inner.package()))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::event::{
        ContextFinalized, FindResult, ListResult, Progress, ProjectMode, SetResult, ShowResult,
        VerifyResult,
    };
    use crate::ui::minimal::MinimalOutputHandler;
    use camino::Utf8Path;
    use cargo_msrv_context::context::SearchMethod;
    use cargo_msrv_context::types::ListMsrvVariant;
    use cargo_msrv_rust_tools::DependencyGraph;
    use cargo_msrv_types::Toolchain;
    use msrv::MSRV;
    use std::sync::Arc;
    use storyteller::EventHandler;
    use version_number::Version;

    #[yare::parameterized(
        exact = { Version::new_full_version(1, 10, 100), "1.10.100\n" },
        minor = { Version::new_base_version(1, 10), "1.10\n" },
    )]
    fn find_with_result(version: Version, expected_stdout: &str) {
        let msrv = MSRV::new(version);
        let min_available = Version::new_full_version(1, 0, 0);
        let max_available = Version::new_full_version(2, 0, 0);

        let event = FindResult::new_msrv(
            msrv,
            "x",
            min_available,
            max_available,
            SearchMethod::Linear,
        );

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), expected_stdout);

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "");
    }

    #[test]
    fn find_without_result() {
        let min_available = Version::new_full_version(1, 0, 0);
        let max_available = Version::new_full_version(2, 0, 0);

        let event = FindResult::none("x", min_available, max_available, SearchMethod::Linear);

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "none\n");
    }

    #[test]
    fn list_direct_deps() {
        let dep_graph = Arc::new(DependencyGraph::empty());
        let event = ListResult::new(ListMsrvVariant::DirectDeps, dep_graph, 0, Vec::new());

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "unsupported\n");
    }

    #[test]
    fn set_output() {
        let event = SetResult::new(
            Version::new_base_version(1, 20),
            Utf8Path::new("/my/path").to_path_buf(),
        );

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "1.20\n");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "");
    }

    #[test]
    fn show_output() {
        let event = ShowResult::new(
            Version::new_full_version(1, 40, 3),
            Utf8Path::new("/my/path").to_path_buf(),
        );

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "1.40.3\n");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "");
    }

    #[test]
    fn verify_true() {
        let event = VerifyResult::compatible(Toolchain::new(
            Version::new_full_version(1, 2, 3),
            "test_target",
            &[],
        ));

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "true\n");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "");
    }

    #[test]
    fn verify_false_no_error_message() {
        let event = VerifyResult::incompatible(
            Toolchain::new(Version::new_full_version(1, 2, 3), "test_target", &[]),
            None,
        );

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "false\n");
    }

    #[test]
    fn verify_false_with_error_message() {
        let event = VerifyResult::incompatible(
            Toolchain::new(Version::new_full_version(1, 2, 3), "test_target", &[]),
            Some("error message".to_string()),
        );

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "false\n");
    }

    fn package(name: &str) -> Option<cargo_msrv_context::SelectedPackage> {
        Some(cargo_msrv_context::SelectedPackage {
            name: name.to_string(),
            path: Utf8Path::new(name).join("Cargo.toml"),
        })
    }

    #[test]
    fn show_output_single_package_has_no_prefix() {
        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(
            ContextFinalized {
                project: ProjectMode::Cargo {
                    workspace: false,
                    packages: vec![package("a").unwrap()],
                },
            }
            .into(),
        );
        handler.handle(
            ShowResult::new(
                Version::new_base_version(1, 40),
                Utf8Path::new("a/Cargo.toml").to_path_buf(),
            )
            .with_package(package("a"))
            .into(),
        );

        let s = handler.inner_success_writer().clone();
        assert_eq!(String::from_utf8_lossy(&s).as_ref(), "1.40\n");
    }

    #[test]
    fn show_output_multiple_packages_are_prefixed() {
        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(
            ContextFinalized {
                project: ProjectMode::Cargo {
                    workspace: true,
                    packages: vec![package("a").unwrap(), package("b").unwrap()],
                },
            }
            .into(),
        );

        for (name, minor) in [("a", 40), ("b", 50)] {
            handler.handle(
                ShowResult::new(
                    Version::new_base_version(1, minor),
                    Utf8Path::new(name).join("Cargo.toml"),
                )
                .with_package(package(name))
                .into(),
            );
        }
        handler.handle(
            VerifyResult::incompatible(
                Toolchain::new(Version::new_full_version(1, 2, 3), "test_target", &[]),
                None,
            )
            .with_package(package("b"))
            .into(),
        );

        let s = handler.inner_success_writer().clone();
        assert_eq!(String::from_utf8_lossy(&s).as_ref(), "a 1.40\nb 1.50\n");

        let f = handler.inner_failure_writer().clone();
        assert_eq!(String::from_utf8_lossy(&f).as_ref(), "b false\n");
    }

    #[test]
    fn unreported_event() {
        let event = Progress::new(1, 100, 50);

        let s = Vec::new();
        let f = Vec::new();
        let handler = MinimalOutputHandler::new(s, f);
        handler.handle(event.into());

        let s = handler.inner_success_writer().clone();
        let s = String::from_utf8_lossy(&s);
        assert_eq!(s.as_ref(), "");

        let f = handler.inner_failure_writer().clone();
        let f = String::from_utf8_lossy(&f);
        assert_eq!(f.as_ref(), "");
    }
}
