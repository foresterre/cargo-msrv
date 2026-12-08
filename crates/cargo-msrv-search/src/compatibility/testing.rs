use crate::TResult;
use crate::compatibility::IsCompatible;
use crate::outcome::Compatibility;
use cargo_msrv_types::Toolchain;
use std::cell::RefCell;
use std::collections::HashSet;
use version_number::Version;

#[derive(Clone)]
pub struct TestRunner {
    accept_versions: HashSet<Version>,
    // we want to save check attempts for later introspection, but `is_compatible` takes `&self`
    // so internal mutability pattern is necessary here
    attempts: RefCell<Vec<Version>>,
    target: &'static str,
}

impl TestRunner {
    pub fn with_ok<'v, T: IntoIterator<Item = &'v Version>>(target: &'static str, iter: T) -> Self {
        Self {
            attempts: RefCell::default(),
            accept_versions: iter.into_iter().cloned().collect(),
            target,
        }
    }

    pub fn attempts(&self) -> Vec<Version> {
        self.attempts.borrow().clone()
    }
}

impl IsCompatible for TestRunner {
    fn is_compatible(&self, toolchain: &Toolchain) -> TResult<Compatibility> {
        let v = toolchain.version();

        self.attempts.borrow_mut().push(v.clone());

        if self.accept_versions.contains(v) {
            Ok(Compatibility::new_success(Toolchain::new(
                v.clone(),
                self.target,
                &[],
            )))
        } else {
            Ok(Compatibility::new_failure(
                Toolchain::new(v.clone(), self.target, &[]),
                "f".to_string(),
            ))
        }
    }
}
