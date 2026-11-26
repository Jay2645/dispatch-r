#!/bin/sh
# Checks that the workspace still forbids `unsafe`, and that every crate takes
# its lint settings from the workspace. A crate that left this out would
# escape the rule without anyone noticing. Run it from the repository root:
#
#     sh scripts/check-crate-lints.sh
#
# It says what is wrong, and exits with status 1 if anything is.

set -u

# Crates allowed to keep lint settings of their own, one path per line. The
# only crates that may ever be listed are the two the no-unsafe rule makes
# room for: the one that loads plugins and the one that runs user scripts.
exempt=''

status=0
if ! awk '
    /^\[workspace\.lints\.rust\][[:space:]]*$/ { in_lints = 1; next }
    /^\[/ { in_lints = 0 }
    in_lints && /^unsafe_code[[:space:]]*=[[:space:]]*"forbid"[[:space:]]*(#.*)?$/ { found = 1 }
    END { exit found ? 0 : 1 }
' Cargo.toml; then
    echo "Cargo.toml: the workspace no longer sets unsafe_code = \"forbid\""
    status=1
fi
if [ "$(printf '%s\n' "$exempt" | grep -c .)" -gt 2 ]; then
    echo "check-crate-lints: at most two crates may be exempt (plugins and scripts)"
    status=1
fi
for manifest in crates/*/Cargo.toml; do
    [ -f "$manifest" ] || continue
    case "
$exempt
" in
    *"
$manifest
"*) continue ;;
    esac
    if ! awk '
        /^\[lints\][[:space:]]*$/ { in_lints = 1; next }
        /^\[/ { in_lints = 0 }
        in_lints && /^workspace[[:space:]]*=[[:space:]]*true[[:space:]]*(#.*)?$/ { found = 1 }
        END { exit found ? 0 : 1 }
    ' "$manifest"; then
        echo "$manifest: does not set \`workspace = true\` under [lints]"
        status=1
    fi
done
exit "$status"
