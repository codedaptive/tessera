//! `StoreContext::take_error`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job (the first store error kept and later ones dropped, the read answering empty; `take_error`
//! hands it over once). The file stays without tests because files are not deleted.
