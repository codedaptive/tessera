//! `StoreContext::disk_path`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job under S-174 (1); Nagatha writes them (resolve-base-store-tests-s174: file reads take `""` as
//! the root and a nested path under it). The file stays without tests because files are not deleted.
