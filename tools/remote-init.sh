#!/bin/bash
# cloud-init for the disposable build box. Shutdown = terminate (set at launch).
set -x
shutdown -h +480            # hard lifetime: 8 h, no matter what
mkdir -p /work/lanes && touch /work/.last && chown -R ubuntu /work
printf 'MaxStartups 200:30:400\nMaxSessions 200\n' > /etc/ssh/sshd_config.d/90-pal.conf; systemctl restart ssh
cat > /usr/local/bin/pal-idle <<'X'
#!/bin/bash
# any live job marks activity (each job is itself limited to 1 h); 15 quiet minutes => power off => terminated
pgrep -f pal-job >/dev/null && touch /work/.last
[ $(( $(date +%s) - $(stat -c %Y /work/.last) )) -gt 900 ] && shutdown -h now
X
chmod +x /usr/local/bin/pal-idle
printf '[Unit]\nDescription=idle check\n[Service]\nType=oneshot\nExecStart=/usr/local/bin/pal-idle\n' > /etc/systemd/system/pal-idle.service
printf '[Timer]\nOnBootSec=20min\nOnUnitActiveSec=1min\n[Install]\nWantedBy=timers.target\n' > /etc/systemd/system/pal-idle.timer
systemctl daemon-reload; systemctl enable --now pal-idle.timer
export DEBIAN_FRONTEND=noninteractive; apt-get update -q && apt-get install -yq build-essential pkg-config libasound2-dev rsync python3 python3-numpy python3-pil
sudo -u ubuntu bash -c 'curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.97.1 -c clippy'
printf '%s\n' '[ -z "${PWD##/work/lanes/*}" ] && [ -f /work/bin/rank.sh ] && . /work/bin/rank.sh; true' >> /home/ubuntu/.profile      # tools/box_rank.sh, for jobs of older tools
touch /work/.ready
# The Slang compiler (the Director's yes of 24 Dec 00:14; docs/VULKAN.md): official release, exactly this version and checksum. After .ready: if it fails, only the Slang shaders cannot be built.
sudo -u ubuntu bash <<'SLANG'
set -eu; V=2026.24.2; SUM=baed51d976d78514d89d1715cc5a6420ac1b4374d909c3f4326558cd5dd3d830; D=/work/slang/$V
[ ! -x "$D/bin/slangc" ] || exit 0
rm -rf "$D.new"; mkdir -p "$D.new"; T="$D.new/slang.tar.gz"
curl -sSfL -o "$T" "https://github.com/shader-slang/slang/releases/download/v$V/slang-$V-linux-aarch64.tar.gz"
echo "$SUM  $T" | sha256sum -c - || { rm -rf "$D.new"; exit 1; }
tar -xzf "$T" -C "$D.new"; rm "$T"; mv "$D.new" "$D"
SLANG
