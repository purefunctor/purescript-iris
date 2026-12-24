use std::env;

fn main() {
    println!("cargo::rerun-if-env-changed=IRIS_BUILD_DATE");
    println!("cargo::rerun-if-env-changed=IRIS_BUILD_REVISION");

    let package_version = env::var("CARGO_PKG_VERSION")
        .expect("invariant violated: Cargo must provide package version");
    let version = match env::var("IRIS_BUILD_REVISION") {
        Ok(revision) => {
            assert!(
                (7..=64).contains(&revision.len())
                    && revision.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "IRIS_BUILD_REVISION must contain 7 to 64 hexadecimal characters"
            );
            let revision = revision.to_ascii_lowercase();
            match env::var("IRIS_BUILD_DATE") {
                Ok(date) => {
                    assert!(
                        date.len() == 8 && date.bytes().all(|byte| byte.is_ascii_digit()),
                        "IRIS_BUILD_DATE must be a date such as 20261225"
                    );
                    format!("{package_version}-dev.{date}.{revision}")
                }
                Err(env::VarError::NotPresent) => format!("{package_version}-dev.{revision}"),
                Err(env::VarError::NotUnicode(_)) => panic!("IRIS_BUILD_DATE must be Unicode"),
            }
        }
        Err(env::VarError::NotPresent) => package_version,
        Err(env::VarError::NotUnicode(_)) => panic!("IRIS_BUILD_REVISION must be Unicode"),
    };

    println!("cargo::rustc-env=IRIS_VERSION={version}");
}
