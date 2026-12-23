#!/bin/bash
# Run heavy CPU work on the disposable AWS box instead of the owner's laptop.
#   tools/remote.sh cargo test -p pal_sim            sync, run remotely, bring back what the job wrote in shots/: pictures, sound, video, small text
#   PAL_LANE=nav tools/remote.sh cargo test -p pal_ai   separate checkout+target, no lock contention
#   tools/remote.sh --back all|PATH,PATH cargo ...   also bring caches, .bin and other large files (same as PAL_BACK=...); without it they are only listed
#   PAL_LANE=nav tools/remote.sh get PATH...         fetch files that stayed on the box without running anything (folders too)
#   tools/remote.sh status | up | down               (up/down: Director only)
set -euo pipefail
cd "$(dirname "$0")/.."
S=~/.palisade; R=us-east-1; TAG=palisade-build; KEY=$S/key
export AWS_PAGER="" AWS_PROFILE=default AWS_REGION=$R
find_box() { aws ec2 describe-instances --filters Name=tag:Name,Values=$TAG Name=instance-state-name,Values=pending,running --query 'Reservations[].Instances[].[InstanceId,PublicIpAddress,InstanceType,LaunchTime]' --output text; }
SSHO=(-i "$KEY" -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile="$S/known_hosts" -o ConnectTimeout=10 -o ServerAliveInterval=30 -o LogLevel=ERROR)
case "${1:-}" in
up)
  [ -z "$(find_box)" ] || { echo "already up: $(find_box)"; exit 0; }
  [ -f "$KEY" ] || ssh-keygen -q -t ed25519 -N '' -C palisade-build -f "$KEY"
  aws ec2 describe-key-pairs --key-names $TAG >/dev/null 2>&1 || aws ec2 import-key-pair --key-name $TAG --public-key-material fileb://"$KEY.pub" >/dev/null
  VPC=$(aws ec2 describe-vpcs --filters Name=isDefault,Values=true --query 'Vpcs[0].VpcId' --output text)
  SG=$(aws ec2 describe-security-groups --filters Name=group-name,Values=$TAG Name=vpc-id,Values="$VPC" --query 'SecurityGroups[0].GroupId' --output text)
  [ "$SG" != None ] || SG=$(aws ec2 create-security-group --group-name $TAG --description "Palisade build box, ssh from owner only" --vpc-id "$VPC" --query GroupId --output text)
  IP=$(curl -4 -sf https://checkip.amazonaws.com)
  aws ec2 authorize-security-group-ingress --group-id "$SG" --protocol tcp --port 22 --cidr "$IP/32" >/dev/null 2>&1 || true
  AMI=$(aws ssm get-parameter --name /aws/service/canonical/ubuntu/server/24.04/stable/current/arm64/hvm/ebs-gp3/ami-id --query Parameter.Value --output text)
  # Spot capacity runs out per type AND zone (box lost 23 Dec 16:36, "no capacity"): try several of both, same price cap, one box only.
  nets=$(aws ec2 describe-subnets --filters Name=default-for-az,Values=true Name=vpc-id,Values="$VPC" --query 'Subnets[].[AvailabilityZone,SubnetId]' --output text)
  for TZ in c8g.16xlarge:d c8g.16xlarge:c m8g.16xlarge:c m8g.16xlarge:d c7g.16xlarge:d c7g.16xlarge:c m7g.16xlarge:c c8g.8xlarge:a c8g.8xlarge:d; do
    T=${TZ%:*}; NET=$(echo "$nets" | awk -v z="$R${TZ#*:}" '$1==z{print $2}'); [ -n "$NET" ] || continue
    if aws ec2 run-instances --image-id "$AMI" --instance-type $T --key-name $TAG --security-group-ids "$SG" --subnet-id "$NET" --associate-public-ip-address \
      --instance-initiated-shutdown-behavior terminate --metadata-options HttpTokens=required \
      --instance-market-options 'MarketType=spot,SpotOptions={MaxPrice=1.40,SpotInstanceType=one-time}' \
      --block-device-mappings 'DeviceName=/dev/sda1,Ebs={VolumeSize=150,VolumeType=gp3,Throughput=500,Iops=6000,DeleteOnTermination=true}' \
      --user-data file://tools/remote-init.sh --tag-specifications "ResourceType=instance,Tags=[{Key=Name,Value=$TAG}]" "ResourceType=volume,Tags=[{Key=Name,Value=$TAG}]" \
      --query 'Instances[0].[InstanceId,InstanceType]' --output text; then break; fi
  done ;;
down) for i in $(find_box | cut -f1); do aws ec2 terminate-instances --instance-ids "$i" --query 'TerminatingInstances[].[InstanceId,CurrentState.Name]' --output text; done; rm -f "$S/host" ;;
status) B=$(find_box); [ -n "$B" ] || { echo "no box running"; exit 0; }; echo "$B"; ssh "${SSHO[@]}" ubuntu@"$(echo "$B" | cut -f2)" 'ls /work/.ready 2>&1; uptime; df -h /work | tail -1; echo "jobs: $(pgrep -fc pal-job || true)"; ls /work/lanes' ;;
""|-h|--help) sed -n 2,8p "$0" ;;
*)
  ONLY=${PAL_BACK_ONLY:-}; [ "${1:-}" != --back ] || { PAL_BACK=$2; shift 2; }; BACK=${PAL_BACK:-}
  case "$*" in *"-p pal_app"*--bake*) BACK="${BACK:+$BACK,}shots/pal_app/home" ;; esac       # the game loads this cache here
  T0=$SECONDS; CM="$S/cm.$$"; SSHO+=(-o ControlMaster=auto -o ControlPath="$CM" -o ControlPersist=30)      # one connection for the whole call
  RS="ssh -i $KEY -o UserKnownHostsFile=$S/known_hosts -o StrictHostKeyChecking=accept-new -o LogLevel=ERROR -o ControlPath=$CM"
  trap 'ssh -o ControlPath="$CM" -O exit box >/dev/null 2>&1 || true; [ "$(readlink "$S/large" 2>/dev/null || true)" != $$ ] || unlink "$S/large"' EXIT
  H=$(cat "$S/host" 2>/dev/null || true)
  if [ -z "$H" ] || ! ssh "${SSHO[@]}" ubuntu@"$H" test -e /work/.ready >/dev/null 2>&1; then H=$(find_box | head -1 | cut -f2); [ -n "$H" ] || { echo "remote box is not running; ask the Director (do not fall back to heavy local runs)"; exit 3; }
    ssh "${SSHO[@]}" ubuntu@"$H" test -e /work/.ready >/dev/null 2>&1 || { echo "box is still starting, retry in a minute"; exit 3; }; echo "$H" > "$S/host"; fi
  L=${PAL_LANE:-}; if [ -z "$L" ]; then p=; for a in "$@"; do [ "$p" = -p ] && L=$a; p=$a; done; fi; L=$(printf %s "${L:-misc}" | tr -cd 'A-Za-z0-9_-'); D=/work/lanes/$L
  # target/tools/kept: one small file per path. It names the lane that holds a newer version than this Mac, or says "here".
  KEPT=target/tools/kept; mkdir -p "$KEPT"; mark() { while IFS= read -r f; do [ -z "$f" ] || echo "$1" > "$KEPT/${f//\//%}"; done; }
  # Baked files are named after their content's sources, so another copy of the tree on this Mac often has them: clone that one first (costs no space) and
  # rsync only compares; it still corrects a difference. Large files then take turns, so that nine bakes do not starve every small transfer.
  TREES="$S/trees"; grep -qxF "$PWD" "$TREES" 2>/dev/null || echo "$PWD" >> "$TREES"
  seed() { while IFS= read -r f; do case "$f" in *.bin) ;; *) continue ;; esac; [ ! -e "$f" ] || continue; got=; case "$f" in *_[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f].bin)
    while IFS= read -r t; do if [ "$t" != "$PWD" ] && [ -f "$t/$f" ]; then mkdir -p "$(dirname "$f")"; cp -c "$t/$f" "$f" 2>/dev/null && got=1 && break; fi; done < "$TREES" ;; esac; [ -n "$got" ] && echo here || echo load; done; }
  turn() { told=; until ln -s $$ "$S/large" 2>/dev/null; do o=$(readlink "$S/large" || true); if [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null; then unlink "$S/large" 2>/dev/null || true; continue; fi
    [ -n "$told" ] || { echo "remote.sh: large files come one job at a time, waiting for process ${o:-?}" >&2; told=1; }; sleep 1; done; }
  back() { [ "$(readlink "$S/large" 2>/dev/null || true)" != $$ ] || unlink "$S/large"; }
  fetch() { [ -n "$1" ] || return 0; local n ok=0; n=$(printf '%s\n' "$1" | seed); case "$n" in *here*) echo "remote.sh: $(printf '%s\n' "$n" | grep -c here) large files were already on this Mac in another copy" >&2 ;; esac
    case "$n" in *load*) turn ;; esac; printf '%s\n' "$1" | rsync -az -e "$RS" --files-from=- ubuntu@"$H":$D/ ./ || ok=1; back
    [ $ok = 0 ] || { echo "remote.sh: bringing files back failed" >&2; return 1; }; printf '%s\n' "$1" | mark here; }
  if [ "${1:-}" = get ]; then shift; [ $# -gt 0 ] || { echo "remote.sh get: which files?"; exit 2; }
    F=$(ssh "${SSHO[@]}" ubuntu@"$H" "cd $D && find $(printf '%q ' "$@") -type f" < /dev/null) && [ -n "$F" ] || { echo "remote.sh: lane $L has no $*" >&2; exit 1; }
    fetch "$F"; echo "remote.sh: $(printf '%s\n' "$F" | wc -l | tr -d ' ') files from lane $L in $((SECONDS-T0)) s" >&2; exit 0; fi
  T1=$SECONDS; ssh "${SSHO[@]}" ubuntu@"$H" "mkdir -p $D/shots $D/target/run && touch /work/.last" < /dev/null
  # Checks the manifests first (exit 4 = yours names a missing file; nothing sent), then syncs by content. PAL_BASE=green: other crates from the verified copy.
  ( . tools/_py.sh; py tools/sync.py --lane "$L" --dest ubuntu@"$H":$D/ --rsh "$RS" -- "$@" ) || exit $?
  T2=$SECONDS; Q=$(printf '%q ' "$@"); rc=0; ID=$(date +%s)_$$
  # The marker is set inside the lane's lock: files of a job that ran while this one was waiting are not ours.
  J='echo $(($(date +%s)-$2)) > target/run/$1.q; touch target/run/$1; timeout 3600 bash -lc "$3"; rc=$?; find shots -type f -newer target/run/$1 -printf "%s\t%p\n" > target/run/$1.all; exit $rc'
  ssh "${SSHO[@]}" ubuntu@"$H" "cd $D && exec -a pal-job flock $D/.lock bash -c $(printf %q "$J") pal-job $ID \$(date +%s) $(printf %q "source ~/.cargo/env; export CARGO_BUILD_JOBS=24 RAYON_NUM_THREADS=16 CARGO_TERM_COLOR=never; $Q")" || rc=$?
  T3=$SECONDS; A=$(ssh "${SSHO[@]}" ubuntu@"$H" "cd $D/target/run && cat $ID.q $ID.all" < /dev/null 2>/dev/null) || true; q=${A%%$'\n'*}
  # lines: "+ path" comes home, "- path" stays, "= text" summary, "! text" what stayed
  A=$(printf '%s\n' "$A" | awk -F'\t' -v back="$BACK" -v only="$ONLY" '
    function under(p, list,  a, n, i) { n = split(list, a, ","); for (i = 1; i <= n; i++) { sub(/\/$/, "", a[i]); if (a[i] != "" && (p == a[i] || index(p, a[i] "/") == 1)) return 1 } return 0 }
    NR > 1 && NF == 2 { l = tolower($2); small = l ~ /\.(txt|md|json|jsonl|csv|tsv|html|log|svg)$/ && $1 <= 1048576; pic = l ~ /\.(png|jpg|gif|wav|mp4)$/; hid = l ~ /\/(cache|\.mac)\//
      y = only != "" ? under($2, only) : (back == "all" || under($2, back) || ((small || pic) && !hid) || l ~ /^shots\/\.mac\/[^\/]*\.tgz$/); print (y ? "+ " : "- ") $2; if (y) { n++; b += $1 } else { k++; c += $1; if (k <= 3) ex = ex " " $2 } }
    END { printf "= %d files, %.1f MB\n", n, b / 1e6; if (k) printf "! %d files, %.1f MB:%s%s\n", k, c / 1e6, ex, (k > 3 ? " ..." : "") }')
  printf '%s\n' "$A" | sed -n 's/^- //p' | mark "$L"; fetch "$(printf '%s\n' "$A" | sed -n 's/^+ //p')" || [ $rc != 0 ] || rc=1
  echo "remote.sh: connect $((T1-T0)) s, sync $((T2-T1)) s, queue ${q:-?} s, run $((T3-T2-${q:-0})) s, back $((SECONDS-T3)) s ($(printf '%s\n' "$A" | sed -n 's/^= //p'))" >&2
  left=$(printf '%s\n' "$A" | sed -n 's/^! //p'); [ -z "$left" ] || [ -n "$ONLY" ] || echo "remote.sh: STAYED ON THE BOX, any copy here is old: $left  Fetch: PAL_LANE=$L tools/remote.sh get <path>. mac.sh run fetches what it is asked to open." >&2
  exit $rc ;;
esac
