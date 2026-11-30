//! The CICS framework resolver (fork 4fdda779 src/resolution/frameworks/cics.ts): the pseudo-conversational
//! `cics-transid:XXXX` hop to the COBOL program that declares transaction id XXXX.

mod cics_framework;
mod cics_transid_index;

pub(super) use cics_framework::CicsFramework;

#[cfg(test)]
mod cics_framework_tests;
#[cfg(test)]
mod cics_transid_index_tests;
