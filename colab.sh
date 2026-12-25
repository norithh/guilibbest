#!/bin/bash
# usage: bash colab.sh [RUNS]   (Google Colab: no mounts allowed, so use proot)
set -e
R=/content/arch
PR=/content/proot/src/proot
export LC_ALL=C
# proot older than 5.4 misses faccessat2, so bash file tests see the host
if [ ! -x $PR ]; then
    apt-get -qq update >/dev/null 2>&1 || true
    apt-get -qq install -y zstd curl git make gcc libtalloc-dev >/dev/null
    git -c advice.detachedHead=false clone -q --depth 1 -b v5.4.0 https://github.com/proot-me/proot /content/proot
    make -s -C /content/proot/src proot >/dev/null
fi
if [ ! -d $R/usr ]; then
    mkdir -p $R && cd /content
    curl -fsSL https://geo.mirror.pkgbuild.com/iso/latest/archlinux-bootstrap-x86_64.tar.zst | tar --zstd -x 2>/dev/null
    cp -a root.x86_64/. $R/ && rm -rf root.x86_64
fi
cp /etc/resolv.conf $R/etc/resolv.conf
echo 'Server = https://geo.mirror.pkgbuild.com/$repo/os/$arch' > $R/etc/pacman.d/mirrorlist
sed -i 's/^CheckSpace/#CheckSpace/; s/^#\?DisableSandbox.*//' $R/etc/pacman.conf
sed -i 's/^DownloadUser/#DownloadUser/' $R/etc/pacman.conf
sed -i '/^\[options\]/a DisableSandbox' $R/etc/pacman.conf
export PROOT_NO_SECCOMP=1
P="$PR -R $R -b /dev -b /proc -b /sys"
$P -0 /bin/bash -c '
set -e
pacman-key --init && pacman-key --populate archlinux
pacman -Syu --noconfirm --needed sudo git curl python sway wtype fontconfig libxkbcommon libglvnd vulkan-icd-loader wayland libx11 mesa
mkdir -p /home/bench && chmod 777 /home/bench
'
$P -i 1000:1000 -w /home/bench /usr/bin/env HOME=/home/bench bash -c '
set -e
rm -rf guilibbest && git clone -q https://github.com/norithh/guilibbest
export XDG_RUNTIME_DIR=$(mktemp -d); unset WAYLAND_DISPLAY
guilibbest/test.sh '"${1:-10}"' colab
'
