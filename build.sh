#!/bin/sh
# Checks that the function compiles, then packages its sources into fn.zip.
# The binary itself is built by the viax platform.
set -e
cd "$(dirname "$0")"

cargo check
rm -f fn.zip
zip -y -q -r fn.zip . -x '.git/*' 'target/*' '.idea/*' '.vscode/*' '.env*' '*.DS_Store' '*.zip'
