//! The rendered answer and only source the caller can prove was delivered or already held.
use crate::tools::explore::session::ExploreEmission;
pub struct ExploreAnswer {
    pub text: String,
    pub emission: ExploreEmission,
}
