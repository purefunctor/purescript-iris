//! PureScript Registry schema types.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct PackageSet {
    pub version: String,
    pub compiler: String,
    pub published: String,
    #[serde(flatten)]
    pub packages: PackageSetPackages,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageSetPackages {
    pub packages: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: semver::Version,
    pub license: String,
    #[serde(default)]
    pub description: Option<String>,
    pub location: Location,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Location {
    GitHub {
        #[serde(rename = "githubOwner")]
        owner: String,
        #[serde(rename = "githubRepo")]
        repo: String,
        subdir: Option<String>,
    },
    Git {
        #[serde(rename = "gitUrl")]
        url: String,
        subdir: Option<String>,
    },
}
