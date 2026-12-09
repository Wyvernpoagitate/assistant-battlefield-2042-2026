#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# txp3-80e5
