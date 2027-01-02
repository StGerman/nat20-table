# The cloud's stories and records in S3 (CON-78; docs/design/cloud-host-fly-design.md §2, decision
# 0141): one private bucket beside Fly's iad, the lobby's leave to it, and a budget alert. Stas
# applies it once, in his account: README.md.

terraform {
  required_version = ">= 1.10"
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 6.0"
    }
  }
}

variable "alert_email" {
  description = "Who is told when the month costs more than it should."
  type        = string
}

variable "month_usd" {
  description = "What a month may cost before the alert, over the whole account."
  type        = number
  default     = 10
}

provider "aws" {
  region = "us-east-1"
  default_tags {
    tags = { project = "nat20" }
  }
}

resource "aws_s3_bucket" "stories" {
  # Names are one space for all of AWS, so it gets an ending of its own.
  bucket_prefix = "nat20-stories-"
}

resource "aws_s3_bucket_public_access_block" "stories" {
  bucket                  = aws_s3_bucket.stories.id
  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}

resource "aws_s3_bucket_ownership_controls" "stories" {
  bucket = aws_s3_bucket.stories.id
  rule {
    object_ownership = "BucketOwnerEnforced"
  }
}

resource "aws_s3_bucket_server_side_encryption_configuration" "stories" {
  bucket = aws_s3_bucket.stories.id
  rule {
    apply_server_side_encryption_by_default {
      sse_algorithm = "AES256"
    }
  }
}

data "aws_iam_policy_document" "tls_only" {
  statement {
    effect    = "Deny"
    actions   = ["s3:*"]
    resources = [aws_s3_bucket.stories.arn, "${aws_s3_bucket.stories.arn}/*"]
    principals {
      type        = "*"
      identifiers = ["*"]
    }
    condition {
      test     = "Bool"
      variable = "aws:SecureTransport"
      values   = ["false"]
    }
  }
}

resource "aws_s3_bucket_policy" "stories" {
  bucket     = aws_s3_bucket.stories.id
  policy     = data.aws_iam_policy_document.tls_only.json
  depends_on = [aws_s3_bucket_public_access_block.stories]
}

# The lobby. Its key is made by hand (README.md), so that it is in no state file.
resource "aws_iam_user" "lobby" {
  name = "nat20-lobby"
}

data "aws_iam_policy_document" "lobby" {
  statement {
    actions   = ["s3:GetObject", "s3:PutObject", "s3:DeleteObject"]
    resources = ["${aws_s3_bucket.stories.arn}/accounts/*"]
  }
  statement {
    actions   = ["s3:ListBucket"]
    resources = [aws_s3_bucket.stories.arn]
    condition {
      test     = "StringLike"
      variable = "s3:prefix"
      values   = ["accounts/*"]
    }
  }
}

resource "aws_iam_user_policy" "lobby" {
  name   = "stories"
  user   = aws_iam_user.lobby.name
  policy = data.aws_iam_policy_document.lobby.json
}

resource "aws_budgets_budget" "month" {
  name         = "nat20-month"
  budget_type  = "COST"
  limit_amount = var.month_usd
  limit_unit   = "USD"
  time_unit    = "MONTHLY"

  dynamic "notification" {
    for_each = { ACTUAL = 50, FORECASTED = 100 }
    content {
      comparison_operator        = "GREATER_THAN"
      notification_type          = notification.key
      threshold                  = notification.value
      threshold_type             = "PERCENTAGE"
      subscriber_email_addresses = [var.alert_email]
    }
  }
}

output "bucket" {
  value = aws_s3_bucket.stories.bucket
}
