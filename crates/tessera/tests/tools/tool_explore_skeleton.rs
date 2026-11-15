//! Explore's adaptive skeleton (S-21). An off-spine polymorphic sibling collapses to its signatures, each trimmed as the
//! fork trims it, while the spans that stay in the answer keep the bytes on disk, indentation included. The named
//! sibling (a qualified method, `AlphaStep.run`) keeps its full body. The spine is a three-callable chain, so the flow
//! must exist before any skeleton can engage.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

/// Name the spine and full-body exemplar; pin both off-spine files so retrieval cannot leave a peer out.
/// Pinned tools.ts:4915-4922 guarantees file admission; its adaptive gate at 6945-6947 still skeletonizes pins.
pub const SKELETON_QUERY: &str = "runPipeline runStage finishStage AlphaStep.run src/steps/beta.ts src/steps/gamma.ts";

const BASE: &str = "export interface Step {\n  run(input: string): string;\n}\n";
const PIPELINE: &str = "import { Step } from './base';\n\nexport function runPipeline(step: Step, input: string): string {\n    return runStage(step, input);\n}\n\nexport function runStage(step: Step, input: string): string {\n    return finishStage(step.run(input));\n}\n\nexport function finishStage(output: string): string {\n    return output;\n}\n";

fn step_file(class: &str, body: &str) -> String {
    format!(
        "import {{ Step }} from './base';\n\nexport class {class} implements Step {{\n    run(input: string): string {{\n        return input + '{body}';\n    }}\n}}\n"
    )
}

/// The five-file repository the skeleton answers are checked on, indexed under `label`.
pub fn skeleton_repo(label: &str) -> IndexedRepo {
    let alpha = step_file("AlphaStep", "a");
    let beta = step_file("BetaStep", "beta");
    let gamma = step_file("GammaStep", "gamma");
    IndexedRepo::new(
        label,
        &[
            ("src/steps/base.ts", BASE),
            ("src/steps/alpha.ts", alpha.as_str()),
            ("src/steps/beta.ts", beta.as_str()),
            ("src/steps/gamma.ts", gamma.as_str()),
            ("src/steps/pipeline.ts", PIPELINE),
        ],
    )
}

#[test]
fn rit_an_off_spine_sibling_collapses_to_trimmed_signatures_and_the_named_file_keeps_its_disk_bytes() {
    let repo = skeleton_repo("explore-skeleton");
    // Admit the full five-file fixture rather than letting the default four-file cap cut a source section.
    let t = explore(&repo, json!({"query": SKELETON_QUERY, "maxFiles": 12}));
    let flow_at = t.find("**Flow (call path among the symbols you queried)**");
    let pipeline_at = t.find("runPipeline (src/steps/pipeline.ts:3)");
    let stage_at = t.find("runStage (src/steps/pipeline.ts:7)");
    let finish_at = t.find("finishStage (src/steps/pipeline.ts:11)");
    assert!(flow_at.is_some(), "{t}");
    assert!(
        pipeline_at.is_some() && pipeline_at < stage_at && stage_at < finish_at,
        "{t}"
    );
    assert!(t.contains("skeleton (signatures only"), "{t}");
    assert!(t.contains("4\t    return runStage(step, input);"), "{t}");
    assert!(t.contains("        return input + 'a';"), "{t}");
    assert_eq!(
        t.matches("\t    run(input: string): string {").count(),
        1,
        "{t}"
    );
    assert_eq!(t.matches("\trun(input: string): string {").count(), 2, "{t}");
    assert!(!t.contains("return input + 'beta';"), "{t}");
    assert!(!t.contains("return input + 'gamma';"), "{t}");
}
