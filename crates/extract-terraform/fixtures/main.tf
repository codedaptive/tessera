terraform {
  required_version = ">= 1.5"
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

provider "aws" {
  region = var.region
}

provider "aws" {
  alias  = "east"
  region = "us-east-2"
}

variable "region" {
  type    = string
  default = "us-east-1"
}

variable "names" {
  type    = list(string)
  default = []
}

locals {
  prefix      = "prod"
  full_name   = "${local.prefix}-app"
  empty       = ""
  max_retries = 3
  tags        = { Name = local.full_name, Env = var.region }
  upper_names = [for n in var.names : upper(n) if n != null]
}

resource "aws_s3_bucket" "my_bucket" {
  provider = aws.east
  bucket   = "${local.prefix}-${var.region}"
  count    = length(var.names)
  name     = var.names[count.index]
  path     = path.module
  ws       = terraform.workspace
  tags = merge(local.tags, {
    Owner = data.aws_caller_identity.current.account_id
  })
  arns = aws_iam_role.all[*].arn
  ids  = aws_iam_role.legacy.*.id
  flag = var.enabled ? true : false

  lifecycle {
    prevent_destroy = true
  }

  dynamic "rule" {
    for_each = var.names
    content {
      id = rule.value
    }
  }
}

resource "google_service_account" "sa" {
  provider = google-beta
}

data "aws_caller_identity" "current" {}

module "vpc" {
  source     = "./modules/vpc"
  version    = "1.0.0"
  count      = 2
  for_each   = toset(var.names)
  depends_on = [aws_iam_role.net]
  cidr       = var.vpc_cidr
  name       = each.value
  providers = {
    aws     = aws.east
    aws.dns = aws
  }
}

module "s3" {
  source = "terraform-aws-modules/s3-bucket/aws"
  bucket = module.vpc.outputs.vpc_id
}

output "vpc_id" {
  value       = module.vpc.vpc_id
  description = <<-EOT
    The VPC id.
  EOT
}

output "account" {
  value = data.aws_caller_identity.current.account_id
}

moved {
  from = aws_instance.old
  to   = aws_instance.new
}

import {
  to = aws_s3_bucket.b
  id = "bucket-name"
}

removed {
  from = module.legacy.aws_iam_role.r
}

check "health" {
  data "http" "ping" {
    url = var.endpoint
  }
  assert {
    condition     = data.http.ping.status_code == 200 && var.strict
    error_message = "unhealthy"
  }
}

block_label unquoted_label {
  x = self.id
}
