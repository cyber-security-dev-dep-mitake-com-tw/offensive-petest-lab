# [VULN] 多年未更新的 base image
FROM node:14.15.0-slim

WORKDIR /app
COPY package.json ./
RUN npm install
COPY . .

# [VULN] 以 root 執行、沒有 healthcheck、沒有 pin digest
EXPOSE 3000
CMD ["node", "index.js"]
