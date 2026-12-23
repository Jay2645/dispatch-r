#!/bin/sh
# Tests scripts/vale-sync.sh with a stand-in for Vale (https://vale.sh/) that
# prints the grammar URL it was given. The script looks up the Vale release in
# .pre-commit-config.yaml. The release number is in a comment such as
# "# frozen: v1.2.3". The test changes the number to v9.9.9 and checks that the
# URL has the new number. Then the test takes the comment out, and the script
# must fail. Run it from the repository root:
#
#     sh scripts/tests/test-vale-sync.sh

set -u
script="$(pwd)/scripts/vale-sync.sh"
config="$(pwd)/.pre-commit-config.yaml"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/bin" "$dir/repo"
cat >"$dir/bin/vale" <<'SH'
#!/bin/sh
echo "$VALE_GRAMMARS_URL"
SH
chmod +x "$dir/bin/vale"
cd "$dir/repo" || exit 2

sed '/repo: https:\/\/github.com\/vale-cli\/vale$/{n;s/# frozen: v[0-9.]*$/# frozen: v9.9.9/;}' \
    "$config" >.pre-commit-config.yaml
url=$(PATH="$dir/bin:$PATH" sh "$script")
if [ "$url" != "https://github.com/vale-cli/vale/releases/download/v9.9.9" ]; then
    echo "test-vale-sync: a bumped release fetched grammars from '$url'" >&2
    exit 1
fi

sed '/repo: https:\/\/github.com\/vale-cli\/vale$/{n;s/ # frozen: v[0-9.]*$//;}' \
    "$config" >.pre-commit-config.yaml
if PATH="$dir/bin:$PATH" sh "$script" >/dev/null 2>&1; then
    echo "test-vale-sync: a rev with no release named was let through" >&2
    exit 1
fi
echo "test-vale-sync: ok"
