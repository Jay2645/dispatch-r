#!/bin/sh
# Starts a container from the Dispatch-R image. The script copies the `--publish`
# option from docs/install.md and starts the container with that option. Then the
# script checks who gets the web page. A device on the home network must get the
# page. A device on the internet must not get it.
#
# The script uses Linux network namespaces to make two pretend devices. The
# first device is at home, and the second device is on the internet. RFC 5737
# and RFC 3849 set aside some addresses for use in examples. Both devices use
# those addresses. The script writes a settings file for the server. The
# settings file lists the home device's network as a local network. The script
# also copies the sample layout from our tests. The server must read the copy.
#
# Tools such as Testcontainers (https://testcontainers.com/) and dgoss
# (https://github.com/goss-org/goss) check a container from the same computer or
# from another container. The script has to send a request from outside the
# computer, because a visitor's request comes from outside. A pretend device can
# send such a request.
#
# Run the script as the system administrator. When the script ends, it removes
# the container, the pretend devices, and the files it made. With --dry-run, the
# script only prints the commands that would set up the network and start the
# container. Usage:
#
#     sudo sh scripts/check-container.sh [--dry-run] <container tool> <image>
#
# The container tool is a command such as docker or podman.

set -eu

run=''
if [ "${1:-}" = --dry-run ]; then
    run='echo'
    shift
fi
if [ $# -ne 2 ]; then
    echo "usage: sudo sh scripts/check-container.sh [--dry-run] <container tool> <image>" >&2
    exit 2
fi
tool=$1
image=$2

port=8080
container=dispatchrr-check

# People copy the `docker run` command from the guide. The script tests the
# `--publish` option of that command. If the option lets the internet in, the
# checks below fail.
publish=$(sed -n 's/^ *--publish \([^ ]*\).*/\1/p' "$(dirname "$0")/../docs/install.md")
if [ -z "$publish" ]; then
    echo "check-container: docs/install.md shows no --publish option" >&2
    exit 1
fi
data=$(mktemp -d)
layout=$(mktemp -d)

# ShellCheck reports this function as unused, but the trap below calls it.
# shellcheck disable=SC2329
clean_up() {
    $run "$tool" rm --force "$container" 2>/dev/null || true
    # A virtual network cable connects each pretend device to this computer.
    # Linux calls the cable a "veth pair". The loop deletes each cable before it
    # deletes the device. If only the device is deleted, Linux takes a moment to
    # remove the cable. If the script starts again in that moment, it fails.
    for name in home away; do
        $run ip link delete "dr-$name" 2>/dev/null || true
        $run ip netns delete "dr-$name" 2>/dev/null || true
    done
    rm -r "$data" "$layout"
}
trap clean_up EXIT

# Makes a pretend device and connects it to this computer with a virtual cable.
add_device() {
    name=$1
    here=$2
    there=$3
    $run ip netns add "dr-$name"
    $run ip link add "dr-$name" type veth peer name eth0 netns "dr-$name"
    $run ip address add "$here/24" dev "dr-$name"
    $run ip link set "dr-$name" up
    $run ip -netns "dr-$name" address add "$there/24" dev eth0
    $run ip -netns "dr-$name" link set eth0 up
    $run ip -netns "dr-$name" route add default via "$here"
}

add_device home 198.51.100.1 198.51.100.2
add_device away 203.0.113.1 203.0.113.2
$run ip address add 2001:db8::1/64 dev dr-away nodad
$run ip -netns dr-away address add 2001:db8::2/64 dev eth0 nodad

cat >"$data/install.toml" <<SETTINGS
port = $port
own_addresses = ["198.51.100.1", "203.0.113.1", "2001:db8::1"]
local_networks = ["198.51.100.0/24"]
layout_folder = "/layout"
SETTINGS
chmod 755 "$data"
chmod 644 "$data/install.toml"

# The sample layout has no settings from JMRI (https://www.jmri.org), so the
# script adds them to the copy.
cp -R "$(dirname "$0")/../crates/jmri-records/tests/layouts/sample.jmri/." "$layout"
mkdir "$layout/profile"
echo 'jmri-implementation.user-files=profile:' >"$layout/profile/profile.properties"
chmod -R a+rX "$layout"

$run "$tool" run --detach --name "$container" --publish "$publish" \
    --volume "$data:/data:ro" --volume "$layout:/layout:ro" "$image"

if [ -n "$run" ]; then
    exit 0
fi

# Makes a pretend device ask the server for the web page. The function prints
# the HTTP status of the answer. If the device cannot connect, the status is 000.
status() {
    ip netns exec "dr-$1" curl --silent --noproxy '*' --globoff --max-time 5 \
        --output /dev/null --write-out '%{http_code}' "http://$2:$port/" || true
}

failed=0
expect() {
    got=$(status "$2" "$3")
    echo "check-container: $1: $got"
    if [ "$got" != "$4" ]; then
        echo "check-container: The HTTP status for $1 was $got. It should be $4." >&2
        failed=1
    fi
}

# The server needs a moment to start.
tries=0
until [ "$(status home 198.51.100.1)" != 000 ] || [ "$tries" -ge 20 ]; do
    tries=$((tries + 1))
    sleep 0.5
done

# First check that the internet device can reach this computer over IPv6. If the
# test network were broken, the IPv6 check below would pass by mistake.
ip netns exec dr-away ping -6 -c 1 -W 2 2001:db8::1 >/dev/null || {
    echo "check-container: The internet device cannot reach this computer over IPv6." >&2
    exit 1
}

expect "a device at home" home 198.51.100.1 200
expect "a device on the internet that uses IPv4" away 203.0.113.1 403
expect "a device on the internet that uses IPv6" away "[2001:db8::1]" 000

tries=0
until "$tool" logs "$container" 2>&1 | grep -q 'read 6 cars' || [ "$tries" -ge 20 ]; do
    tries=$((tries + 1))
    sleep 0.5
done

if ! "$tool" logs "$container" 2>&1 | grep -q 'read 6 cars'; then
    echo "check-container: The server did not read the 6 cars of the sample layout." >&2
    failed=1
fi

if [ "$failed" -ne 0 ]; then
    "$tool" logs "$container" >&2
fi
exit "$failed"
