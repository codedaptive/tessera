use super::builder_client_test_support::script;
use super::BuilderClient;

mod integration {
    use super::*;

    #[test]
    fn the_pid_is_the_childs_own() {
        // The stand-in answers its first request with its own pid ($$) as the files changed.
        let body = r#"printf '{"op":"ready","pid":1}\n'; read -r line; printf '{"id":1,"ok":true,"result":{"filesChanged":%s}}\n' $$; read -r line"#;
        let client = BuilderClient::start(script(body).0);
        let pid = client.pid().unwrap();
        assert_eq!(client.sync("/x/r"), Ok(pid as usize));
    }
}
