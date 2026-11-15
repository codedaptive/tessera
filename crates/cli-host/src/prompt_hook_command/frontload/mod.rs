//! Which indexed project the hook front-loads (fork `planFrontload`, `directory.ts` :871 at `4fdda779`).

mod frontload_plan;
mod frontload_probes;
mod plan_frontload;
mod store_probes;
pub(crate) use frontload_plan::FrontloadPlan;
pub(crate) use frontload_probes::FrontloadProbes;
pub(crate) use plan_frontload::plan_frontload;
pub(crate) use store_probes::StoreProbes;

#[cfg(test)]
mod plan_frontload_tests;
#[cfg(test)]
mod store_probes_tests;
