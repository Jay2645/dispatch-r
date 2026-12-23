#!/bin/sh
# Tests the wording checks in scripts/check-comments.sh on a throwaway
# repository. These must be reported:
#
# - a comment about how a review or a change went
# - "id" as a word in prose
# - a one-line doc comment that only repeats the name below it
#
# These must pass:
#
# - ID in capitals
# - `id` in backticks or in fenced example code
# - a doc comment that adds to the name
# - `id` in a web address
# - the name of a mode, such as "review mode"
# - a person who reviews a switch list
# - a label with an old code printed on it
# - "no longer" or "used to" about what the program does
#
# Run the test from the repository root:
#
#     sh scripts/tests/test-check-comment-wording.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-comments.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q .
failures=0

cat >bad.rs <<'RS'
// The reader trims spaces after review.
// This came up in review, so the list is sorted.
/// The track's id.
pub struct A;
/// The name.
pub name: String,
/// The road name.
pub road_name: String,
/// The DCC address.
pub DccAddress: u16,
/// Id of the track.
pub struct C;
/// The car.
pub struct Car {
/// The parse.
pub const fn parse(
// A reviewer pointed out that the list must be sorted.
// Per review, the list is sorted.
// Sorted after code review.
/// A yard.
    Yard,
/// The car.
pub struct Car;
RS

cat >good.rs <<'RS'
/// The track's ID, as JMRI writes it.
pub struct B;
/// Where `id` comes from: the location's ID and a number.
pub id: String,
/// The name a crew sees on the switch list.
pub name: String,
/// The name.
/// It is never empty.
pub other: String,
/// An idea, an idle loop, and an identity.
pub idea: String,
// The slot is no longer held once the train has stopped.
/// The buffer used to read the file.
// See https://station.example/cars?id=3 for the format.
// In review mode, the layout stays locked.
// The reviewer of a switch list signs here.
/// Shows the old code beside the new one on the label.
/// Looks up a car by `get(id)`, as `Cars::get(id)` does.
/// ```
/// let id = cars.first().id;
/// ```
pub struct D;
RS

git add bad.rs good.rs
found=$(sh "$script" 2>/dev/null)

# Each line of bad.rs that must be reported, and the start of the reason.
for expected in "1:history of" "2:history of" "3:write ID" "5:only repeats" "7:only repeats" \
    "9:only repeats" "11:write ID" "13:only repeats" "15:only repeats" \
    "17:history of" "18:history of" "19:history of" "20:only repeats" "22:only repeats"; do
    line=${expected%%:*}
    reason=${expected#*:}
    if ! printf '%s\n' "$found" | grep "^bad.rs:$line:" | grep -q "<- $reason"; then
        echo "FAIL: bad.rs line $line was not reported as \"$reason\""
        failures=$((failures + 1))
    fi
done
case $found in
*good.rs*)
    echo "FAIL: good.rs was reported:"
    printf '%s\n' "$found" | grep good.rs
    failures=$((failures + 1))
    ;;
esac

[ "$failures" -eq 0 ] || exit 1
echo "test-check-comment-wording: ok"
