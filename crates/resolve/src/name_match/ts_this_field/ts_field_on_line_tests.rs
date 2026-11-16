use super::ts_field_on_line::ts_field_on_line;
use super::ts_field_read::TsFieldRead;

// Fork name-matcher.ts:30136-30141,30221-30237.
#[test]
fn zut_typed_field() {
    assert!(matches!(ts_field_on_line("    next: Service;", "next"), Some(TsFieldRead::Type(t)) if t == "Service"));
}
// Fork :30139,30221-30237.
#[test]
fn zut_constructed_field() {
    assert!(matches!(ts_field_on_line("this.child = new Service();", "child"), Some(TsFieldRead::Type(t)) if t == "Service"));
}
// Fork :30138,30221-30237.
#[test]
fn zut_optional_generic_field() {
    assert!(matches!(ts_field_on_line("private readonly mailer?: Mailer<T>", "mailer"), Some(TsFieldRead::Type(t)) if t == "Mailer"));
}
// Fork :30138,30221-30237.
#[test]
fn zut_definite_field() {
    assert!(matches!(ts_field_on_line("mailer!: Mailer", "mailer"), Some(TsFieldRead::Type(t)) if t == "Mailer"));
}
// Fork :30137,30221-30237.
#[test]
fn zut_typeof_is_unhandled() {
    assert!(matches!(ts_field_on_line("storage: typeof DraftHub", "storage"), Some(TsFieldRead::Unhandled)));
}
// Fork :30140,30221-30237.
#[test]
fn zut_wrapper_is_unhandled() {
    assert!(matches!(ts_field_on_line("x = this._register(new Emitter())", "x"), Some(TsFieldRead::Unhandled)));
}
// Fork :30141,30221-30237.
#[test]
fn zut_injector_is_unhandled() {
    assert!(matches!(ts_field_on_line("http = inject(HttpClient)", "http"), Some(TsFieldRead::Unhandled)));
}
// Fork :30125-30127,30223-30227 enforce whole field tokens.
#[test]
fn zut_larger_or_private_token_does_not_match() {
    assert!(ts_field_on_line("nextOne: Service", "next").is_none());
    assert!(ts_field_on_line("#next: Service", "next").is_none());
}
// Fork :30136-30141,30221-30237 do not accept method calls as declarations.
#[test]
fn zut_method_call_is_not_a_declaration() {
    assert!(ts_field_on_line("this.next.register();", "next").is_none());
}
// Fork :30229-30237 tries patterns before positions.
#[test]
fn zut_pattern_order_precedes_position_order() {
    assert!(matches!(ts_field_on_line("child = new A(); child: B", "child"), Some(TsFieldRead::Type(t)) if t == "B"));
}
