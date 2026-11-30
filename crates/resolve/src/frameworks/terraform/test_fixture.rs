//! Terraform graph fixtures derived from the VPC sample.

use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};
use crate::driver::ReferenceResolver;

pub(super) fn fixture(provider_kind: NodeKind) -> MemoryContext {
    let lang = Language::Terraform;
    let mut ctx = context_of(vec![
        node("root-file", NodeKind::File, "main.tf", "main.tf", "main.tf", lang, 1),
        node("root-vpc", NodeKind::Class, "aws_vpc.this", "aws_vpc.this", "main.tf", lang, 1),
        node("root-name", NodeKind::Variable, "name", "var.name", "variables.tf", lang, 1),
        node("root-vpc-id", NodeKind::Variable, "vpc_id", "var.vpc_id", "variables.tf", lang, 4),
        node("root-output", NodeKind::Variable, "vpc_id", "output.vpc_id", "outputs.tf", lang, 1),
        node("provider", provider_kind, "aws", "provider.aws", "providers.tf", lang, 1),
        node("endpoints-file", NodeKind::File, "main.tf", "main.tf", "modules/vpc-endpoints/main.tf", lang, 1),
        node("endpoints-vpc-id", NodeKind::Variable, "vpc_id", "var.vpc_id", "modules/vpc-endpoints/variables.tf", lang, 4),
        node("endpoints-create", NodeKind::Variable, "create", "var.create", "modules/vpc-endpoints/variables.tf", lang, 1),
        node("flow-create", NodeKind::Variable, "create", "var.create", "modules/flow-log/variables.tf", lang, 1),
        node("flow-name", NodeKind::Variable, "name", "var.name", "modules/flow-log/variables.tf", lang, 4),
        node("flow-vpc-id", NodeKind::Variable, "vpc_id", "var.vpc_id", "modules/flow-log/variables.tf", lang, 7),
        node("example-local", NodeKind::Variable, "name", "local.name", "examples/complete/main.tf", lang, 1),
        node("example-vpc", NodeKind::Module, "vpc", "module.vpc", "examples/complete/main.tf", lang, 4),
        node("example-endpoints", NodeKind::Module, "vpc_endpoints", "module.vpc_endpoints", "examples/complete/main.tf", lang, 9),
        node("example-registry", NodeKind::Module, "rds_security_group", "module.rds_security_group", "examples/complete/main.tf", lang, 14),
        node("registry-decoy-vpc-id", NodeKind::Variable, "vpc_id", "var.vpc_id", "examples/complete/terraform-aws-modules/security-group/aws/variables.tf", lang, 1),
    ]);
    for (path, text) in [
        ("main.tf", "resource \"aws_vpc\" \"this\" {}\n"),
        ("variables.tf", "variable \"name\" {}\n\n\nvariable \"vpc_id\" {}\n"),
        ("outputs.tf", "output \"vpc_id\" {\n  value = aws_vpc.this[0].id\n}\n"),
        ("providers.tf", "provider \"aws\" {}\n"),
        ("modules/vpc-endpoints/main.tf", "vpc_id = var.vpc_id\n"),
        ("modules/vpc-endpoints/variables.tf", "variable \"create\" {}\n\n\nvariable \"vpc_id\" {}\n"),
        ("modules/flow-log/main.tf", "create = var.create\n"),
        ("modules/flow-log/variables.tf", "variable \"create\" {}\n\n\nvariable \"name\" {}\n\n\nvariable \"vpc_id\" {}\n"),
        ("examples/complete/main.tf", "locals { name = \"example\" }\n\n\nmodule \"vpc\" {\n  source = \"../../\"\n  name = local.name\n}\n\nmodule \"vpc_endpoints\" {\n  source = \"../../modules/vpc-endpoints\"\n  vpc_id = module.vpc.vpc_id\n}\n\nmodule \"rds_security_group\" {\n  source = \"terraform-aws-modules/security-group/aws\"\n}\n"),
        ("examples/complete/outputs.tf", "output \"vpc_id\" {\n  value = module.vpc.vpc_id\n}\n"),
        ("envs/prod.tfvars", "name = \"production\"\n"),
        ("envs/main.tf", "name = var.name\n"),
        ("examples/complete/terraform-aws-modules/security-group/aws/variables.tf", "variable \"vpc_id\" {}\n"),
    ] {
        ctx.add_file(path, text);
    }
    ctx
}

pub(super) fn answer(ctx: &MemoryContext, path: &str, name: &str, kind: EdgeKind) -> Option<String> {
    let r = uref("caller", name, kind.into(), path, Language::Terraform, 1);
    ReferenceResolver::new(ctx).resolve_one(&r).map(|found| found.target_node_id)
}

pub(super) fn report(rows: Vec<(&str, Option<String>, Option<&str>)>) {
    let mut failures = Vec::new();
    for (name, actual, expected) in rows {
        if actual.as_deref() == expected {
            eprintln!("PASS {name}");
        } else {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "rows failed:\n{}", failures.join("\n"));
}
