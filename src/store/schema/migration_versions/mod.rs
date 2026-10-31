//! The migrations, one per file (`v2.rs` to `v16.rs`), each as the fork's `src/db/migrations.ts` defines it.
//! `MIGRATIONS` lists them in order.

mod v10;
mod v11;
mod v12;
mod v13;
mod v14;
mod v15;
mod v16;
mod v2;
mod v3;
mod v4;
mod v5;
mod v6;
mod v7;
mod v8;
mod v9;

pub(in crate::store::schema) use v10::V10;
pub(in crate::store::schema) use v11::V11;
pub(in crate::store::schema) use v12::V12;
pub(in crate::store::schema) use v13::V13;
pub(in crate::store::schema) use v14::V14;
pub(in crate::store::schema) use v15::V15;
pub(in crate::store::schema) use v16::V16;
pub(in crate::store::schema) use v2::V2;
pub(in crate::store::schema) use v3::V3;
pub(in crate::store::schema) use v4::V4;
pub(in crate::store::schema) use v5::V5;
pub(in crate::store::schema) use v6::V6;
pub(in crate::store::schema) use v7::V7;
pub(in crate::store::schema) use v8::V8;
pub(in crate::store::schema) use v9::V9;

#[cfg(test)]
mod fork_hash;
#[cfg(test)]
mod v10_tests;
#[cfg(test)]
mod v11_tests;
#[cfg(test)]
mod v12_tests;
#[cfg(test)]
mod v13_tests;
#[cfg(test)]
mod v14_tests;
#[cfg(test)]
mod v15_tests;
#[cfg(test)]
mod v16_tests;
#[cfg(test)]
mod v2_tests;
#[cfg(test)]
mod v3_tests;
#[cfg(test)]
mod v4_tests;
#[cfg(test)]
mod v5_tests;
#[cfg(test)]
mod v6_tests;
#[cfg(test)]
mod v7_tests;
#[cfg(test)]
mod v8_tests;
#[cfg(test)]
mod v9_tests;
