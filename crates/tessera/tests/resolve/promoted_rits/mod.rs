//! Repo integration tests requested in Orc #11964 after FO-6a, FO-6c, FO-18 and COBOL/VB.NET extraction promoted.
//! These join real discovery/extraction, resolution, index/sync and store; every test proves an outcome, not a speed.

mod cobol_context_reads;
mod cobol_copybook_cics;
mod cobol_sequence;
mod fixture;
mod framework_routes;
mod python_imports;
mod python_members;
mod vbnet_edges;
mod vbnet_negatives;
