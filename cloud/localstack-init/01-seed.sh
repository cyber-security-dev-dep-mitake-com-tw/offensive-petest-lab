#!/bin/bash
# LocalStack ready.d 腳本：建立故意錯誤設定的雲端資源。
# LocalStack 在服務就緒後自動執行此目錄下的腳本。
set -e

echo "[cloud-init] creating misconfigured resources..."

# [VULN] 公開可讀的 S3 bucket，裡面放著機密
awslocal s3 mb s3://company-backups 2>/dev/null || true
echo "FLAG{s3_public_bucket_leak}" > /tmp/secret.txt
echo "db_backup_password=SuperSecret123" >> /tmp/secret.txt
awslocal s3 cp /tmp/secret.txt s3://company-backups/db/secret.txt 2>/dev/null || true
awslocal s3api put-bucket-acl --bucket company-backups --acl public-read 2>/dev/null || true

# [VULN] 過度權限的 IAM 使用者，access key 寫死在檔案
awslocal iam create-user --user-name dev-ci 2>/dev/null || true
awslocal iam attach-user-policy --user-name dev-ci \
  --policy-arn arn:aws:iam::aws:policy/AdministratorAccess 2>/dev/null || true
awslocal iam create-access-key --user-name dev-ci > /tmp/dev-ci-key.json 2>/dev/null || true
mkdir -p /tmp/leaked
cp /tmp/dev-ci-key.json /tmp/leaked/aws_credentials.json 2>/dev/null || true

# [VULN] 一個允許匿名 assume 的 role
awslocal iam create-role --role-name public-lambda-role \
  --assume-role-policy-document '{"Version":"2012-10-17","Statement":[{"Effect":"Allow","Principal":"*","Action":"sts:AssumeRole"}]}' 2>/dev/null || true

# [VULN] Secrets Manager 裡的機密
awslocal secretsmanager create-secret --name prod/db \
  --secret-string '{"user":"root","password":"FLAG{secrets_manager_pwned}"}' 2>/dev/null || true

echo "[cloud-init] done"
