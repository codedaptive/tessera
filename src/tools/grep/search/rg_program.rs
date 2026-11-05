/// Port of grep-core.ts `searchStage`'s nullish executable selection; empty overrides are retained.
pub(crate) fn rg_program(rg_path: Option<&str>, env_rg: Option<&str>) -> String {
    rg_path.or(env_rg).unwrap_or("rg").to_owned()
}
