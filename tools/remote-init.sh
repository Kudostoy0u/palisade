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
