#!/usr/bin/env bash
# Compares the dump of each fixture with the one from php-parser-in-rust: tests/fixtures.sh <binary>
set -euo pipefail

binary=$(realpath "$1")
cd "$(dirname "$0")/fixtures"

failed=0
for file in *.php; do
    if ! diff -u "$file.dump" <("$binary" "$file"); then
        failed=1
    fi
done
[ "$failed" = 0 ] && echo "all fixtures match"
exit "$failed"
