#[path = "package_manager/add.rs"]
mod add;
#[path = "package_manager/build.rs"]
mod build;
#[path = "package_manager/mcp.rs"]
mod mcp;
#[cfg(unix)]
#[path = "package_manager/native.rs"]
mod native;
#[path = "package_manager/new.rs"]
mod new;
#[path = "package_manager/run.rs"]
mod run;
#[path = "support.rs"]
mod support;
#[path = "package_manager/test.rs"]
mod test;
#[path = "package_manager/vendor.rs"]
mod vendor;
#[path = "package_manager/watch.rs"]
mod watch;
