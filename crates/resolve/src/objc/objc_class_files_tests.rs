//! The files declaring an Objective-C class as a call sees them (fork `objcClassFiles`, name-matcher.ts:8589-8616).

use super::objc_class_files::objc_class_files;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn class(ctx: &mut MemoryContext, id: &str, file: &str, language: Language, start: u32, end: u32) {
    let mut n = node(id, NodeKind::Class, "ViewController", "ViewController", file, language, start);
    n.end_line = end;
    ctx.add_node(n);
}

fn files_from(ctx: &MemoryContext, file: &str) -> Vec<String> {
    let r = uref("m", "self.view.refresh", EdgeKind::Calls.into(), file, Language::Objc, 5);
    objc_class_files("ViewController", &r, ctx)
}

const OWN: &str = "#import \"Base.h\"\n@interface ViewController : OFObject\n@end\n";
const IMPLEMENTATION: &str = "#import \"ViewController.h\"\n@implementation ViewController\n- (void)viewDidLoad\n{\n\t[self.view refresh];\n}\n@end\n";

#[test]
fn zut_one_declaring_file_keeps_every_file_the_calling_one_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App/ViewController.h", OWN);
    ctx.add_file("Lib/ViewController+Extras.h", "@interface ViewController (Extras)\n@end\n");
    ctx.add_file("App/ViewController.m", IMPLEMENTATION);
    class(&mut ctx, "h", "App/ViewController.h", Language::Objc, 2, 3);
    class(&mut ctx, "x", "Lib/ViewController+Extras.h", Language::Objc, 1, 2);
    class(&mut ctx, "m", "App/ViewController.m", Language::Objc, 2, 7);
    class(&mut ctx, "m2", "App/ViewController.m", Language::Objc, 2, 7);
    class(&mut ctx, "swift", "App/ViewController.swift", Language::Swift, 1, 9);
    assert_eq!(
        files_from(&ctx, "App/ViewController.m"),
        ["App/ViewController.m", "App/ViewController.h", "Lib/ViewController+Extras.h"]
    );
}

#[test]
fn zut_namesakes_in_separate_apps_keep_only_the_calling_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Demo A/ViewController.h", OWN);
    ctx.add_file("Demo B/ViewController.h", OWN);
    ctx.add_file("Demo B/ViewController.m", IMPLEMENTATION);
    ctx.add_file("Demo B/Sub/ViewController+X.h", "@interface ViewController ()\n@end\n");
    class(&mut ctx, "a", "Demo A/ViewController.h", Language::Objc, 2, 3);
    class(&mut ctx, "b", "Demo B/ViewController.h", Language::Objc, 2, 3);
    class(&mut ctx, "bm", "Demo B/ViewController.m", Language::Objc, 2, 7);
    class(&mut ctx, "sub", "Demo B/Sub/ViewController+X.h", Language::Objc, 1, 2);
    assert_eq!(files_from(&ctx, "Demo B/ViewController.m"), ["Demo B/ViewController.m", "Demo B/ViewController.h"]);
}

#[test]
fn zut_an_interface_outside_the_class_node_s_lines_does_not_count() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A/ViewController.h", OWN);
    ctx.add_file("B/ViewController.h", OWN);
    class(&mut ctx, "a", "A/ViewController.h", Language::Objc, 2, 3);
    class(&mut ctx, "b", "B/ViewController.h", Language::Objc, 3, 3);
    assert_eq!(files_from(&ctx, "C/ViewController.m"), ["A/ViewController.h", "B/ViewController.h"]);
}

#[test]
fn zut_no_class_node_no_files() {
    assert!(files_from(&MemoryContext::default(), "A/ViewController.m").is_empty());
}
