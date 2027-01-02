# The stories' bucket on AWS (CON-78)

`main.tf` makes one private bucket in `us-east-1`, the lobby's user with leave to read, write, list
and delete under `accounts/` in it and nothing else, and a budget alert by e-mail (design
`docs/design/cloud-host-fly-design.md` §2). A few friends cost cents a month.

Once, on a Mac signed in to AWS (`aws sts get-caller-identity` answers):

```bash
cd deploy/aws
terraform init
terraform apply -var alert_email=<your address>
```

Then give the lobby the bucket and a key. The key goes straight to Fly and into no file:

```bash
bucket=$(terraform output -raw bucket)
aws iam create-access-key --user-name nat20-lobby \
  --query 'AccessKey.[AccessKeyId,SecretAccessKey]' --output text |
  { read -r id secret; fly secrets set --app nat20-lobby --stage \
      NAT20_BUCKET="$bucket" AWS_ACCESS_KEY_ID="$id" AWS_SECRET_ACCESS_KEY="$secret"; }
```

`terraform.tfstate` stays on that Mac; it holds names, no secret. A new key is the second block
again, then `aws iam delete-access-key` for the old one.

To read what the games left, with your own sign-in:
`aws s3 ls --recursive "s3://$bucket/accounts/"`.
