#!/bin/sh
# Checks that the workspace still forbids `unsafe`, and that every crate takes
# its lint settings from the workspace. A crate that left this out would
# escape the rule without anyone noticing. Every crate also takes each setting
# under [workspace.package], such as the license, from there.
#
# Similar tools: cargo's missing_lints_inheritance lint passes a crate that has
# a [lints] table of its own. Its unused_workspace_package_fields lint passes a
# setting that at least one crate takes. Run this script from the repository
# root:
#
#     sh scripts/check-crate-lints.sh
#
# Lists every found problem. If anything is wrong, the script exits with status
# 1.

set -u

# Crates allowed to keep lint settings of their own, one path per line. The
# no-unsafe rule makes room for the crate that loads plugins and the crate that
# runs user scripts, so only those may ever be listed.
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

shared=$(awk '
    /^\[workspace\.package\][[:space:]]*$/ { in_package = 1; next }
    /^\[/ { in_package = 0 }
    in_package && match($0, /^[a-z-]+/) { print substr($0, 1, RLENGTH) }
' Cargo.toml)
if [ -z "$shared" ]; then
    echo "Cargo.toml: no settings found under [workspace.package]"
    status=1
fi

for manifest in crates/*/Cargo.toml; do
    [ -f "$manifest" ] || continue
    for setting in $shared; do
        grep -Eq "^$setting\.workspace[[:space:]]*=[[:space:]]*true" "$manifest" && continue
        echo "$manifest: does not set \`$setting.workspace = true\`"
        status=1
    done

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
