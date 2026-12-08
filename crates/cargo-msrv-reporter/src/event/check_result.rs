use crate::Event;
use crate::event::Message;
use crate::event::shared::compatibility::Compatibility;
use cargo_msrv_types::Toolchain;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CheckResult {
    #[serde(flatten)]
    pub compatibility: Compatibility,
}

impl CheckResult {
    pub fn compatible(toolchain: impl Into<Toolchain>) -> Self {
        Self {
            compatibility: Compatibility::compatible(toolchain),
        }
    }

    pub fn incompatible(toolchain: impl Into<Toolchain>, error: Option<String>) -> Self {
        Self {
            compatibility: Compatibility::incompatible(toolchain, error),
        }
    }

    pub fn toolchain(&self) -> &Toolchain {
        self.compatibility.toolchain()
    }

    pub fn is_compatible(&self) -> bool {
        self.compatibility.is_compatible()
    }
}

impl From<CheckResult> for Event {
    fn from(it: CheckResult) -> Self {
        Message::CheckResult(it).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Event;
    use crate::TestReporterWrapper;
    use crate::event::Message;
    use storyteller::EventReporter;
    use version_number::Version;

    #[yare::parameterized(
        exact = { Version::new_full_version(1, 2, 3), "1.2.3" },
        minor = { Version::new_base_version(1, 2), "1.2" },
    )]
    fn reported_compatible_toolchain(version: Version, expected: &str) {
        let reporter = TestReporterWrapper::default();
        let event = CheckResult::compatible(Toolchain::new(version, "test_target", &[]));

        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["toolchain"]["version"], expected);

        reporter.get().report_event(event.clone()).unwrap();

        assert_eq!(
            reporter.wait_for_events(),
            vec![Event::unscoped(Message::CheckResult(event)),]
        );
    }

    #[yare::parameterized(
        none = { None },
        some = {Some("whoo!".to_string()) },
    )]
    fn reported_incompatible_toolchain(error_message: Option<String>) {
        let reporter = TestReporterWrapper::default();
        let event = CheckResult::incompatible(
            Toolchain::new(Version::new_full_version(1, 2, 3), "test_target", &[]),
            error_message,
        );

        reporter.get().report_event(event.clone()).unwrap();

        assert_eq!(
            reporter.wait_for_events(),
            vec![Event::unscoped(Message::CheckResult(event)),]
        );
    }
}
