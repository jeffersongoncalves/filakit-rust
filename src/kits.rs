//! The Filakit starter kits embedded in the binary. `src/starterkits.json` is
//! rebuilt from the profile repo's plugins.json by `.github/workflows/update-filakit.yml`.

use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StarterKit {
    pub title: String,
    pub package: String,
}

static PACKAGE_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)v(\d+)$").unwrap());
static TITLE_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)v(\d+)").unwrap());

impl StarterKit {
    /// Filament version from the package suffix (`filakitv5`), else from the
    /// title (v3 kits have no suffix: `Fila Kit v3`).
    pub fn detect_version(&self) -> Option<String> {
        PACKAGE_VERSION
            .captures(&self.package)
            .or_else(|| TITLE_VERSION.captures(&self.title))
            .map(|m| format!("v{}", &m[1]))
    }
}

pub struct Kits(pub Vec<StarterKit>);

impl Kits {
    pub fn embedded() -> Self {
        Self(
            serde_json::from_str(include_str!("starterkits.json")).expect("valid starterkits.json"),
        )
    }

    /// Versions in first-seen order.
    pub fn versions(&self) -> Vec<String> {
        let mut versions = Vec::new();
        for v in self.0.iter().filter_map(StarterKit::detect_version) {
            if !versions.contains(&v) {
                versions.push(v);
            }
        }
        versions
    }

    pub fn by_version(&self, version: &str) -> Vec<&StarterKit> {
        self.0
            .iter()
            .filter(|k| k.detect_version().as_deref() == Some(version))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kit(title: &str, package: &str) -> StarterKit {
        StarterKit {
            title: title.into(),
            package: package.into(),
        }
    }

    #[test]
    fn detects_version_from_package_suffix() {
        assert_eq!(
            kit("Filakit v5", "jeffersongoncalves/filakitv5").detect_version(),
            Some("v5".into())
        );
        assert_eq!(
            kit("Filakit", "jeffersongoncalves/filakitV4").detect_version(),
            Some("v4".into())
        );
    }

    #[test]
    fn detects_version_from_title_for_v3_kits() {
        assert_eq!(
            kit("Teamkit v3", "jeffersongoncalves/teamkit").detect_version(),
            Some("v3".into())
        );
    }

    #[test]
    fn returns_none_when_version_cannot_be_detected() {
        assert_eq!(
            kit("Custom Kit", "vendor/custom-kit").detect_version(),
            None
        );
    }

    #[test]
    fn groups_kits_by_version_in_order() {
        let kits = Kits(vec![
            kit("Filakit v5", "jeffersongoncalves/filakitv5"),
            kit("Nativekit v5", "jeffersongoncalves/nativekitv5"),
            kit("Filakit v4", "jeffersongoncalves/filakitv4"),
            kit("Filakit v3", "jeffersongoncalves/filakit"),
            kit("Custom", "vendor/custom"),
        ]);
        assert_eq!(kits.versions(), ["v5", "v4", "v3"]);
        assert_eq!(kits.by_version("v5").len(), 2);
        assert!(kits.by_version("v2").is_empty());
    }

    #[test]
    fn embedded_list_starts_with_base_kit_v5() {
        let kits = Kits::embedded();
        assert_eq!(kits.0[0].title, "Base Kit v5");
        assert!(kits.versions().contains(&"v3".to_string()));
    }
}
