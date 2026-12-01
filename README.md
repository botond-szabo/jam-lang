# Jam Language 
Jam is a programmable YAML superset built for modern CI/CD pipelines.

The language will use the `.jam` or the `.jaml` file extension to prevent conflicts with other tools.

Below is an example syntax of Jam using actions from GitHub's Actions marketplace.

```jam
@import checkout from "gh:actions/checkout@v4"
@import setup_node from "gh:actions/setup-node@v4"

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - @use checkout

      - @use setup_node:
          node-version: 20
          cache: npm

      - run: npm ci
      - run: npx vitest run
```
