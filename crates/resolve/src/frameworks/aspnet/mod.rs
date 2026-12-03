//! The ASP.NET framework resolver (fork 4fdda779 src/resolution/frameworks/csharp.ts, `aspnetResolver`): detection
//! and the name conventions for controllers, services, repositories, models and view models. The fork's route
//! extraction (`extract`, `postExtract`) is not ported here.

mod aspnet_framework;
mod detect_aspnet;
mod resolve_aspnet;

pub(super) use aspnet_framework::AspnetFramework;

#[cfg(test)]
mod aspnet_framework_tests;
#[cfg(test)]
mod detect_aspnet_tests;
#[cfg(test)]
mod resolve_aspnet_tests;
