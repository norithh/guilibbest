#!/bin/bash
# usage: bash colab.sh [RUNS]   (run as root, e.g. in Google Colab)
set -e
R=/content/arch
if [ ! -d $R/usr ]; then
    apt-get -qq update && apt-get -qq install -y zstd curl
    mkdir -p $R && cd /content
    curl -fsSL https://geo.mirror.pkgbuild.com/iso/latest/archlinux-bootstrap-x86_64.tar.zst | tar --zstd -x
    cp -a root.x86_64/. $R/ && rm -rf root.x86_64
fi
mountpoint -q $R || mount --bind $R $R
for d in dev proc sys; do mountpoint -q $R/$d || mount --rbind /$d $R/$d; done
cp /etc/resolv.conf $R/etc/resolv.conf
echo 'Server = https://geo.mirror.pkgbuild.com/$repo/os/$arch' > $R/etc/pacman.d/mirrorlist
sed -i 's/^CheckSpace/#CheckSpace/' $R/etc/pacman.conf
chroot $R /bin/bash -c '
set -e
pacman-key --init && pacman-key --populate archlinux
pacman -Syu --noconfirm --needed sudo git curl python sway wtype fontconfig libxkbcommon libglvnd vulkan-icd-loader wayland libx11 mesa
id bench >/dev/null 2>&1 || useradd -m bench
echo "bench ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/bench
su bench -c "cd ~ && rm -rf guilibbest && git clone -q https://github.com/norithh/guilibbest && export XDG_RUNTIME_DIR=\$(mktemp -d) && unset WAYLAND_DISPLAY && guilibbest/test.sh '"${1:-10}"' colab"
'
