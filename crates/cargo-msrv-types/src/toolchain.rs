use std::sync::OnceLock;
use version_number::Version;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Toolchain {
    version: Version,
    target: &'static str,
    components: &'static [&'static str],
    #[serde(skip)]
    spec: OnceLock<String>,
}

impl Toolchain {
    pub fn new(
        version: Version,
        target: &'static str,
        components: &'static [&'static str],
    ) -> Self {
        Self {
            version,
            target,
            components,
            spec: OnceLock::new(),
        }
    }

    pub fn spec(&self) -> &str {
        self.spec
            .get_or_init(|| make_toolchain_spec(&self.version, self.target))
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn components(&self) -> &'static [&'static str] {
        self.components
    }

    pub fn target(&self) -> &str {
        self.target
    }
}

impl std::fmt::Display for Toolchain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.spec()))
    }
}

fn make_toolchain_spec(version: &Version, target: &str) -> String {
    format!("{}-{}", version, target)
}

#[cfg(test)]
mod tests_toolchain_spec {
    use super::*;

    #[test]
    fn get_spec() {
        let version = Version::new_full_version(1, 2, 3);
        let toolchain = Toolchain::new(version, "x", &[]);

        assert_eq!(toolchain.spec(), "1.2.3-x");
    }

    #[yare::parameterized(
        full = { Version::new_full_version(1, 2, 3), "1.2.3-x" },
        minor = { Version::new_base_version(1, 2), "1.2-x" },
    )]
    fn get_version(version: Version, expected_spec: &str) {
        let toolchain = Toolchain::new(version.clone(), "x", &[]);

        assert_eq!(toolchain.version(), &version);
        assert_eq!(toolchain.spec(), expected_spec);
        assert_eq!(toolchain.to_string(), expected_spec);
    }

    #[yare::parameterized(
        minor = { Version::new_base_version(1, 91), "1.91" },
        explicit_patch = { Version::new_full_version(1, 91, 0), "1.91.0" },
    )]
    fn serialized_version(version: Version, expected: &str) {
        let toolchain = Toolchain::new(version, "x", &[]);
        let json = serde_json::to_value(toolchain).unwrap();

        assert_eq!(json["version"], expected);
    }

    #[test]
    fn get_target() {
        let version = Version::new_full_version(1, 2, 3);
        let toolchain = Toolchain::new(version, "x", &[]);

        assert_eq!(toolchain.target(), "x");
    }

    #[test]
    fn get_components() {
        let version = Version::new_full_version(1, 2, 3);
        let toolchain = Toolchain::new(version, "x", &["hello", "chris!"]);

        assert_eq!(toolchain.components(), &["hello", "chris!"]);
    }
}

#[cfg(test)]
mod tests_make_toolchain_spec {
    use super::*;

    #[test]
    fn display() {
        let version = Version::new_full_version(1, 2, 3);
        let toolchain = Toolchain::new(version, "y", &[]);

        let spec = format!("{}", toolchain);

        assert_eq!(spec, "1.2.3-y");
    }

    #[test]
    fn make_spec() {
        let version = Version::new_full_version(1, 2, 3);
        let spec = make_toolchain_spec(&version, "y");

        assert_eq!(spec, "1.2.3-y");
    }

    #[test]
    fn display_ignores_components() {
        let version = Version::new_full_version(1, 2, 3);
        let toolchain = Toolchain::new(version, "y", &["to", "be", "ignored"]);

        let spec = format!("{}", toolchain);

        assert_eq!(spec, "1.2.3-y");
    }
}
