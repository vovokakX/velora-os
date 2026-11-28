#!/usr/bin/env bash
# Downloads the firmware of Intel Wi-Fi cards from linux-firmware into
# build/firmware/intel/iwlwifi, checked by SHA-256. Intel's licence allows
# redistribution in binary form (docs/licenses/IWLWIFI-FIRMWARE.txt); the
# files are not kept in the repository. build.sh puts them into the image
# when VELORA_WIFI_FIRMWARE=1. The driver only checks them for now:
# uploading them to the card is NOT IMPLEMENTED (D63).

set -euo pipefail
cd "$(dirname "$0")/.."

BASE="https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain/intel/iwlwifi"
DIR="build/firmware/intel/iwlwifi"
# SHA-256 and name, one per card family (velora_iwlwifi::DEVICES).
FILES="
c52bcaa0595f64d5fb32b7db3dd4b832ea7bf78f1037bcafc19d9c0f5c5c617e iwlwifi-7265D-29.ucode
1336afcd028ed094d1fe33893c84c273bb5711be52970040344a75a12f276d56 iwlwifi-8265-36.ucode
05f4c12514fddfd56fea660b3d2eb6b6e6f4a87a324d5d40464050312ddca911 iwlwifi-9260-th-b0-jf-b0-46.ucode
9a0c5d938646942f9798e6212579c25771e4bb44301cd409b82abe361ca2c3e0 iwlwifi-9000-pu-b0-jf-b0-46.ucode
19db22bb74427b2be3490ea3dcd19f1a4f1821233c9bfdec822be5a10cf8d335 iwlwifi-cc-a0-77.ucode
8f1b9bb98739a402d8414b7855b2c42256550ede329d06947d0f431f538dde77 iwlwifi-QuZ-a0-hr-b0-77.ucode
ecea9a005669b81279eef906bfdd62cd8a0356e73dfa01901a16b3aae4356dc8 iwlwifi-ty-a0-gf-a0-89.ucode
"

mkdir -p "$DIR"
echo "$FILES" | while read -r sum name; do
    [ -n "$name" ] || continue
    f="$DIR/$name"
    if echo "$sum  $f" | sha256sum -c --quiet - 2>/dev/null; then
        continue
    fi
    echo "==> fetching $name"
    curl -fsSL -o "$f" "$BASE/$name"
    echo "$sum  $f" | sha256sum -c --quiet -
done
