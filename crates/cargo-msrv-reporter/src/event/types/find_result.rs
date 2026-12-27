use crate::Event;
use crate::event::Message;
use crate::event::subcommand_result::SubcommandResult;
use crate::typed_bool::{False, True};
use cargo_msrv_context::SelectedPackage;
use cargo_msrv_context::context::SearchMethod;
use msrv::MSRV;
use version_number::Version;

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct FindResult {
    #[serde(skip)]
    pub target: String,
    #[serde(skip)]
    pub minimum_version: Version,
    #[serde(skip)]
    pub maximum_version: Version,
    #[serde(skip)]
    pub search_method: SearchMethod,

    #[serde(skip)]
    declared_msrv: Option<MSRV>,

    #[serde(skip_serializing_if = "Option::is_none")]
    package: Option<SelectedPackage>,

    result: ResultDetails,
}

impl FindResult {
    pub fn new_msrv(
        version: MSRV,
        target: impl Into<String>,
        min: Version,
        max: Version,
        search_method: SearchMethod,
    ) -> Self {
        Self {
            target: target.into(),
            minimum_version: min,
            maximum_version: max,

            search_method,
            declared_msrv: None,

            package: None,

            result: ResultDetails::Determined {
                version,
                success: True,
            },
        }
    }

    pub fn none(
        target: impl Into<String>,
        min: Version,
        max: Version,
        search_method: SearchMethod,
    ) -> Self {
        Self {
            target: target.into(),
            minimum_version: min,
            maximum_version: max,

            search_method,

            declared_msrv: None,
            package: None,

            result: ResultDetails::Undetermined { success: False },
        }
    }

    pub fn with_package(mut self, package: Option<SelectedPackage>) -> Self {
        self.package = package;
        self
    }

    pub fn package(&self) -> Option<&SelectedPackage> {
        self.package.as_ref()
    }

    pub fn with_declared_msrv(mut self, declared_msrv: Option<MSRV>) -> Self {
        self.declared_msrv = declared_msrv;
        self
    }

    pub fn declared_msrv(&self) -> Option<&MSRV> {
        self.declared_msrv.as_ref()
    }

    pub fn msrv(&self) -> Option<&MSRV> {
        if let Self {
            result: ResultDetails::Determined { version, .. },
            ..
        } = self
        {
            Some(version)
        } else {
            None
        }
    }
}

impl From<FindResult> for SubcommandResult {
    fn from(it: FindResult) -> Self {
        SubcommandResult::Find(it)
    }
}

impl From<FindResult> for Event {
    fn from(it: FindResult) -> Self {
        Message::SubcommandResult(it.into()).into()
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
#[serde(untagged)]
enum ResultDetails {
    Determined { version: MSRV, success: True },
    Undetermined { success: False },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TestReporterWrapper;
    use crate::event::Message;
    use storyteller::EventReporter;

    #[test]
    fn reported_msrv_determined_event() {
        let reporter = TestReporterWrapper::default();
        let version = MSRV::new(Version::new_full_version(1, 3, 0));
        let min = Version::new_base_version(1, 0);
        let max = Version::new_full_version(1, 4, 0);

        let event = FindResult::new_msrv(version, "x", min, max, SearchMethod::Linear);
        reporter.get().report_event(event.clone()).unwrap();

        let events = reporter.wait_for_events();
        assert_eq!(
            &events,
            &[Event::unscoped(Message::SubcommandResult(
                SubcommandResult::Find(event)
            ))]
        );

        let inner = &events[0].message;
        assert!(
            matches!(inner, Message::SubcommandResult(SubcommandResult::Find(res)) if res.msrv() == Some(&MSRV::new(Version::new_full_version(1, 3, 0))))
        );
    }

    #[test]
    fn reported_msrv_undetermined_event() {
        let reporter = TestReporterWrapper::default();
        let min = Version::new_base_version(1, 0);
        let max = Version::new_full_version(1, 4, 0);

        let event = FindResult::none("x", min, max, SearchMethod::Linear);

        reporter.get().report_event(event.clone()).unwrap();

        let events = reporter.wait_for_events();
        assert_eq!(
            &events,
            &[Event::unscoped(Message::SubcommandResult(
                SubcommandResult::Find(event)
            ))]
        );

        let inner = &events[0].message;
        assert!(
            matches!(inner, Message::SubcommandResult(SubcommandResult::Find(res)) if res.msrv().is_none())
        );
    }
}
