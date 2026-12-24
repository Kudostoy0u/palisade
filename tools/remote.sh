#!/bin/bash
# Run heavy CPU work on the disposable AWS box instead of the owner's laptop.
#   tools/remote.sh cargo test -p pal_sim            sync, run remotely, bring back what the job wrote in shots/: pictures, sound, video, small text
#   PAL_LANE=nav tools/remote.sh cargo test -p pal_ai   separate checkout+target, no lock contention
#   tools/remote.sh --back all|PATH,PATH cargo ...   also bring caches, .bin and other large files (same as PAL_BACK=...); without it they are only listed
#   PAL_LANE=nav tools/remote.sh get PATH...         fetch files that stayed on the box without running anything (folders too)
#   tools/remote.sh log [LANE [JOB]]                 the whole output of a job, newest first, also after a cut connection: the job goes on on the box and
#                                                    its output is kept there for 6 hours (/work/logs). Without a lane: the last 20 jobs. No need to run it again
#   tools/remote.sh status                           every box: load, dollars an hour, which lanes live there, idle or not
#   tools/remote.sh up [--more] | down [BOX] | move [BOX] LANE... | release BOX | home BOX | handover     Director only; up to four boxes in each of two regions, named a to h (tools/boxes.py); second region: PAL_REGION=us-west-2 tools/remote.sh up --more
#       move: these lanes live on that box from now on, or on the least loaded one (their files on the old one count as lost unless fetched). release: promo*, green*, mac_green* and qa*
#       lanes live there, and nothing else. home: new lanes start there. handover: a box is gone, the others take its lanes
if [ -f "$(dirname "$0")/_loose.sh" ]; then . "$(dirname "$0")/_loose.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
S=~/.palisade; R=${PAL_REGION:-us-east-1}; TAG=palisade-build; KEY=$S/key
export AWS_PAGER="" AWS_PROFILE=default AWS_REGION=$R
# Which box a lane lives on (tools/boxes.py): ~/.palisade/release for the lanes of a release, host.LANE if there is one, otherwise host. A lane never lives on two boxes.
host_of() { case "$1" in promo*|green*|mac_green*|qa*) cat "$S/release" 2>/dev/null && return 0 ;; esac; cat "$S/host.$1" 2>/dev/null || cat "$S/host" 2>/dev/null || true; }
put() { printf '%s\n' "$2" > "$1.new.$$" && mv -f "$1.new.$$" "$1"; }
boxes() { ( export PAL_NO_WAIT=1; . tools/_py.sh; py tools/boxes.py "$@" ); }
find_box() { local r; for r in us-east-1 us-west-2; do aws ec2 describe-instances --region $r --filters Name=tag:Name,Values=$TAG Name=instance-state-name,Values=pending,running --query 'Reservations[].Instances[].[InstanceId,PublicIpAddress,InstanceType,LaunchTime]' --output text || return 1; done; }
SSHO=(-i "$KEY" -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile="$S/known_hosts" -o ConnectTimeout=10 -o ServerAliveInterval=30 -o LogLevel=ERROR)
case "${1:-}" in
up)
  [[ "${2:-}" =~ ^(--more)?$ ]] || { echo "up [--more]"; exit 2; }
  mkdir "$S/up.lock" 2>/dev/null || { echo "another up is running (~/.palisade/up.lock)"; exit 2; }; trap 'rmdir "$S/up.lock"' EXIT
  c=0; boxes room ${2:+"$2"} || c=$?; [ $c != 9 ] || exit 0; [ $c = 0 ] || exit $c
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
  for TZ in c8g.16xlarge:d c8g.16xlarge:c m8g.16xlarge:c m8g.16xlarge:d c7g.16xlarge:d c7g.16xlarge:c m7g.16xlarge:c c8g.8xlarge:a c8g.8xlarge:d c8g.16xlarge:b m8g.16xlarge:b c7g.16xlarge:b; do
    T=${TZ%:*}; NET=$(echo "$nets" | awk -v z="$R${TZ#*:}" '$1==z{print $2}'); [ -n "$NET" ] || continue
    if aws ec2 run-instances --image-id "$AMI" --instance-type $T --key-name $TAG --security-group-ids "$SG" --subnet-id "$NET" --associate-public-ip-address \
      --instance-initiated-shutdown-behavior terminate --metadata-options HttpTokens=required \
      --instance-market-options 'MarketType=spot,SpotOptions={MaxPrice=1.40,SpotInstanceType=one-time}' \
      --block-device-mappings 'DeviceName=/dev/sda1,Ebs={VolumeSize=350,VolumeType=gp3,Throughput=500,Iops=6000,DeleteOnTermination=true}' \
      --user-data file://tools/remote-init.sh --tag-specifications "ResourceType=instance,Tags=[{Key=Name,Value=$TAG}]" "ResourceType=volume,Tags=[{Key=Name,Value=$TAG}]" \
      --query 'Instances[0].[InstanceId,InstanceType]' --output text; then ok=1; break; fi
  done
  [ -n "${ok:-}" ] || { echo "no box could be started"; exit 1; }
  boxes started ;;
status|down|move|release|home|handover) boxes "$@" ;;
log) H=$(host_of "${2:--}"); [ -n "$H" ] || { echo "no box is known"; exit 3; }; [[ "${2:-}${3:-}" =~ ^[A-Za-z0-9_-]*$ ]] || { echo "remote.sh log LANE [JOB]"; exit 2; }
  if [ -z "${2:-}" ]; then for H in $(cat "$S/host" "$S/release" "$S"/host.* 2>/dev/null | sort -u); do ssh "${SSHO[@]}" ubuntu@"$H" 'cd /work/logs 2>/dev/null || exit 0; ls -t */*.log | head -20 | while read -r f; do e=$(tail -1 "$f" | cut -c1-60); case "$e" in "== exit "*) ;; *) e="== no end yet" ;; esac; echo "${f%.log}  $e  $(head -1 "$f" | cut -c1-110)"; done' < /dev/null; done
  else ssh "${SSHO[@]}" ubuntu@"$H" "cd /work/logs/$2 2>/dev/null && f=\$(ls -t ${3:-*}.log 2>/dev/null | head -1) && [ -n \"\$f\" ] || { echo 'no output kept for $2 ${3:-}' >&2; exit 1; }; cat \"\$f\"; case \"\$(tail -1 \"\$f\")\" in '== exit '*) ;; *) echo '== no end yet: the job is still running, or it was ended from outside' ;; esac"; fi ;;
""|-h|--help) sed -n 2,14p "$0" ;;
*)
  [ ! -f "$S/hold.json" ] || [ "${1:-}" = get ] || ( . tools/_py.sh; py tools/hold.py wait box "$@" )      # tools/hold.sh: one important run goes first
  ONLY=${PAL_BACK_ONLY:-}; [ "${1:-}" != --back ] || { PAL_BACK=$2; shift 2; }; BACK=${PAL_BACK:-}
  case "$*" in *"-p pal_app"*--bake*) BACK="${BACK:+$BACK,}shots/pal_app/home" ;; esac       # the game loads this cache here
  T0=$SECONDS; CM="$S/cm.$$"; SSHO+=(-o ControlMaster=auto -o ControlPath="$CM" -o ControlPersist=30)      # one connection for the whole call
  RS="ssh -i $KEY -o UserKnownHostsFile=$S/known_hosts -o StrictHostKeyChecking=accept-new -o LogLevel=ERROR -o ControlPath=$CM"
  trap 'ssh -o ControlPath="$CM" -O exit box >/dev/null 2>&1 || true; [ "$(readlink "$S/large" 2>/dev/null || true)" != $$ ] || unlink "$S/large"; [ -z "${SEAT:-}" ] || [ "$(readlink "$SEAT" 2>/dev/null || true)" != $$ ] || unlink "$SEAT"' EXIT
  L=${PAL_LANE:-}; if [ -z "$L" ]; then p=; for a in "$@"; do [ "$p" = -p ] && L=$a; p=$a; done; fi; L=$(printf %s "${L:-misc}" | tr -cd 'A-Za-z0-9_-'); D=/work/lanes/$L
  H=$(host_of "$L")
  if [ -z "$H" ] || ! ssh "${SSHO[@]}" ubuntu@"$H" test -e /work/.ready >/dev/null 2>&1; then
    # Only a box that is really gone is replaced here, and only when it was the only one: one missing answer must never move a lane.
    B=$(find_box | cut -f2) || { echo "the box does not answer, and AWS cannot be asked which ones are running; retry in a minute"; exit 3; }; [ -n "$B" ] || { echo "remote box is not running; ask the Director (do not fall back to heavy local runs)"; exit 3; }
    if [ -z "$H" ] || ! printf '%s\n' "$B" | grep -qxF "$H"; then [ "$(printf '%s\n' "$B" | grep -c .)" = 1 ] && [ "$(grep -c . "$S/boxes" 2>/dev/null || true)" -le 1 ] && [ ! -f "$S/host.$L" ] || { echo "the box where lane $L lived is gone: the Director runs tools/remote.sh handover"; exit 3; }; H=$B; NEW=1; fi
    ssh "${SSHO[@]}" ubuntu@"$H" test -e /work/.ready >/dev/null 2>&1 || { echo "the box ($H) does not answer: it is starting or very busy, retry in a minute"; exit 3; }; [ -z "${NEW:-}" ] || put "$S/host" "$H"; fi
  # A lane that is new everywhere goes to the least loaded box by itself.
  if [ "$(grep -c . "$S/boxes" 2>/dev/null || true)" -gt 1 ] 2>/dev/null && [ ! -f "$S/host.$L" ] && [ "${1:-}" != get ]; then case "$L" in promo*|green*|mac_green*|qa*) ;; *)
    ssh "${SSHO[@]}" ubuntu@"$H" "[ ! -d $D ]" < /dev/null 2>/dev/null && { boxes place "$L" || true; N=$(host_of "$L"); [ "$N" = "$H" ] || { ssh -o ControlPath="$CM" -O exit box > /dev/null 2>&1 || true; H=$N; }; } ;; esac; fi
  # target/tools/kept: one small file per path. It names the lane that holds a newer version than this Mac, or says "here".
  KEPT=target/tools/kept; mkdir -p "$KEPT"; mark() { while IFS= read -r f; do [ -z "$f" ] || echo "$1" > "$KEPT/${f//\//%}"; done; }
  # Baked files are named after their content's sources, so another copy of the tree on this Mac often has them: clone that one first (costs no space) and
  # rsync only compares; it still corrects a difference. Large files then take turns, so that nine bakes do not starve every small transfer.
  TREES="$S/trees"; grep -qxF "$PWD" "$TREES" 2>/dev/null || echo "$PWD" >> "$TREES"
  seed() { while IFS= read -r f; do case "$f" in *.bin) ;; *) continue ;; esac; [ ! -e "$f" ] || continue; got=; case "$f" in *_[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f].bin)
    while IFS= read -r t; do if [ "$t" != "$PWD" ] && [ -f "$t/$f" ]; then mkdir -p "$(dirname "$f")"; cp -c "$t/$f" "$f" 2>/dev/null && got=1 && break; fi; done < "$TREES" ;; esac; [ -n "$got" ] && echo here || echo load; done; }
  # nothing large comes home during a quiet window, not even for the job that the window lets through
  quiet() { [ -f "$S/hold.json" ] || return 1; local t u; t=$(<"$S/hold.json"); case "$t" in *'"mode": "quiet"'*) ;; *) return 1 ;; esac; u=${t#*'"until": '}; u=${u%%[!0-9]*}; [ "${u:-0}" -gt "$(date +%s)" ]; }
  turn() { told=; while quiet; do [ -n "$told" ] || { echo "remote.sh: this Mac is being measured, large files come home afterwards" >&2; told=1; }; sleep 15; done
    told=; until ln -s $$ "$S/large" 2>/dev/null; do o=$(readlink "$S/large" || true); if [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null; then unlink "$S/large" 2>/dev/null || true; continue; fi
    [ -n "$told" ] || { echo "remote.sh: large files come one job at a time, waiting for process ${o:-?}" >&2; told=1; }; sleep 2; done; }
  back() { [ "$(readlink "$S/large" 2>/dev/null || true)" != $$ ] || unlink "$S/large"; }
  fetch() { [ -n "$1" ] || return 0; local n ok=0; n=$(printf '%s\n' "$1" | seed); case "$n" in *here*) echo "remote.sh: $(printf '%s\n' "$n" | grep -c here) large files were already on this Mac in another copy" >&2 ;; esac
    case "$n" in *load*) turn ;; esac; printf '%s\n' "$1" | rsync -az -e "$RS" --files-from=- ubuntu@"$H":$D/ ./ || ok=1; back
    [ $ok = 0 ] || { echo "remote.sh: bringing files back failed" >&2; return 1; }; printf '%s\n' "$1" | mark here; }
  if [ "${1:-}" = get ]; then shift; [ $# -gt 0 ] || { echo "remote.sh get: which files?"; exit 2; }
    F=$(ssh "${SSHO[@]}" ubuntu@"$H" "cd $D && find $(printf '%q ' "$@") -type f" < /dev/null) && [ -n "$F" ] || { echo "remote.sh: lane $L has no $*" >&2; exit 1; }
    fetch "$F"; echo "remote.sh: $(printf '%s\n' "$F" | wc -l | tr -d ' ') files from lane $L in $((SECONDS-T0)) s" >&2; exit 0; fi
  # Reading the tree and copying costs the owner's laptop processor time: two jobs at a time do it, the others wait asleep (30 jobs a minute brought it down on 23 Dec).
  # The upload seat goes in the order of arrival, lanes of a release first. A ticket is seatq/CLASS.TIME.PROCESS; one whose process is gone does not count. Only the head of the queue looks often.
  SEAT=; seat() {
    [ -d "$S" ] || return 0
    local n i o f k c=2 t; case "$L" in promo*|green*|mac_green*|qa*) c=0 ;; merge_*|preview_*|pv_*) c=1 ;; esac; SC=$c      # releases, then previews and what goes into them, then everybody (Production, 24 Dec)
    mkdir -p "$S/seatq"; o=$(date +%s); local from=$o; t="$S/seatq/$c.$from.$$"
    while :; do
      if [ $c = 2 ] && [ $(($(date +%s)-from)) -ge 300 ]; then rm -f "$t"; c=1; t="$S/seatq/1.$from.$$"; fi      # nobody starves: after five minutes it stands among the desks, in order of arrival (Production, 24 Dec 00:53)
      [ -e "$t" ] || : > "$t"
      case "$(cat "$S/laptop" 2>/dev/null || true)" in *" brake "*) sleep 15; continue ;; *" remote "*) n=1 ;; *" free load "[0-9].*" ours "[01].*|*" free load "1[0-9].*" ours "[01].*|*" free load "2[0-4].*" ours "[01].*) n=4 ;; *) n=2 ;; esac      # four while this Mac has room: load under 25 and our programs under two processors (Director, 24 Dec 00:17: 34 waited 187 s for jobs of 20 s)
      k=0; for f in "$S/seatq/"*; do [ "$f" != "$t" ] || break; if kill -0 "${f##*.}" 2>/dev/null; then k=$((k+1)); else rm -f "$f"; fi; done
      if [ "$k" -ge "$n" ]; then if [ "$k" -lt $((n+3)) ]; then sleep 1; else sleep 5; fi; continue; fi      # the next three look every second: a free seat is not left empty
      for i in $(seq 1 "$n"); do
        if ln -s $$ "$S/seat.$i" 2>/dev/null; then SEAT="$S/seat.$i"; rm -f "$t"; return 0; fi
        o=$(readlink "$S/seat.$i" || true); [ -z "$o" ] || kill -0 "$o" 2>/dev/null || unlink "$S/seat.$i" 2>/dev/null || true
      done; sleep 1
    done; }
  unseat() { [ -z "$SEAT" ] || { [ "$(readlink "$SEAT" 2>/dev/null || true)" != $$ ] || unlink "$SEAT"; SEAT=; }; }
  # A lane without source starts as a copy of the lane that worked last on that box: the comparison by content below then sends only what differs (a whole tree is 12 MB, up to 30 s of this Mac's
  # uplink with the seat held; 24 Dec). It is filled beside and moved in whole, so that a second job of the lane never sees half of it. If it does not work, everything is sent as before.
  T1=$SECONDS; ssh "${SSHO[@]}" ubuntu@"$H" "mkdir -p $D/shots $D/target/run && touch /work/.last; [ -d $D/crates ] || ! mkdir $D/.seed 2>/dev/null || {
    n=\$(ls -dt /work/lanes/*/target/run | sed 's,/target/run\$,,' | while read -r d; do [ \$d = $D ] || [ ! -f \$d/tools/remote.sh ] || [ ! -d \$d/crates/pal_app ] || { echo \$d; break; }; done)
    [ -z \"\$n\" ] || { cd \$n && cp -r --no-preserve=timestamps crates docs tools qa publish Cargo.toml Cargo.lock $D/.seed/ 2>/dev/null; cd $D/.seed && for x in *; do [ -e $D/\$x ] || mv -nT \$x $D/\$x; done; }; rm -rf $D/.seed; }; true" < /dev/null
  # Checks the manifests first (exit 4 = yours names a missing file; nothing sent), then syncs by content. PAL_BASE=green: other crates from the verified copy.
  ( PAL_BOX=1; . tools/_py.sh ); TS=$SECONDS; seat; TG=$SECONDS; sy=0; ( export PAL_NO_WAIT=1 PAL_SENT="$S/sent.$$"; . tools/_py.sh; py() { exec /usr/bin/nice -n 15 python3 "$@"; }; py tools/sync.py --lane "$L" --dest ubuntu@"$H":$D/ --rsh "$RS" -- "$@" ) || sy=$?; unseat; [ ! -d "$S" ] || echo "$(date +%s) ${SC:-0} $((TG-TS)) $((SECONDS-TG)) $L $(cat "$S/sent.$$" 2>/dev/null || true)" >> "$S/seat.log"; rm -f "$S/sent.$$"; [ $sy = 0 ] || exit $sy      # when, class, seconds waited, seconds held, lane
  T2=$SECONDS; Q=$(printf '%q ' "$@"); rc=0; ID=$(date +%s)_$$
  # The marker is set inside the lane's lock: files of a job that ran while this one was waiting are not ours.
  J='echo $(($(date +%s)-$2)) > target/run/$1.q; touch target/run/$1; mkdir -p "/work/logs/$5"; find /work/logs -type f -name "*.log" -mmin +360 -delete; o="/work/logs/$5/$1.log"; echo "== $(date +%T) ${3##*CARGO_TERM_COLOR=never; }" > "$o"; t0=$(date +%s); { { { nice -n $4 timeout 3600 bash -lc "$3" 4>&-; echo $? > target/run/$1.rc; } 2>&3 3>&- | tee -a -p "$o" 3>&-; } 3>&1 1>&4 | tee -a -p "$o" >&2; } 4>&1; rc=$(cat target/run/$1.rc 2>/dev/null); rc=${rc:-1}; echo "== exit $rc after $(($(date +%s)-t0)) s" >> "$o"; find shots -type f -newer target/run/$1 -printf "%s\t%p\n" > target/run/$1.all; g=$(df -k / | awk "NR==2 {print int(\$4 / 1048576)}"); if [ "$g" -lt 20 ] && [ -f tools/box_tidy.sh ]; then echo "build box: only $g GB free, compiler output of idle lanes is being cleared (/work/tidy.log)" >&2; (setsid bash tools/box_tidy.sh > /dev/null 2>&1 < /dev/null 9>&- &); fi; exit $rc'
  # Long jobs give way to short checks (measured 23 Dec with five heavy jobs beside one check: 2.3 s instead of 7.7 s); alone they still get the whole box.
  # Who goes first, how many processors a job gets and how many long trials run at once is decided on the box: tools/box_rank.sh (nice is only for a box without it).
  N=15; TH=16; case "$L" in promo*|green*|mac_green*) N=0; TH=48 ;; esac
  ssh "${SSHO[@]}" ubuntu@"$H" "cd $D && q0=\$(date +%s); mkdir -p /work/bin; [ -e /work/bin/rank.sh ] || cp tools/box_rank.sh /work/bin/rank.sh 2>/dev/null; [ -e /work/places ] || cp tools/box_queue/* /work/ 2>/dev/null; [ -e /work/bin/timing.sh ] || cp tools/box_timing.sh /work/bin/timing.sh 2>/dev/null; PAL_CMD=$(printf %q "$*"); [ ! -f /work/bin/rank.sh ] || . /work/bin/rank.sh; exec -a pal-job flock $D/.lock bash -c $(printf %q "$J") pal-job $ID \$q0 $(printf %q "source ~/.cargo/env; export CARGO_BUILD_JOBS=$TH RAYON_NUM_THREADS=$TH CARGO_TERM_COLOR=never; $Q") $N $L" || rc=$?
  [ $rc != 255 ] || echo "remote.sh: the connection was cut. The job goes on on the box; do not start it again. Its output: tools/remote.sh log $L $ID   Its files afterwards: PAL_LANE=$L tools/remote.sh get <path>" >&2
  T3=$SECONDS; A=$(ssh "${SSHO[@]}" ubuntu@"$H" "cd $D/target/run && cat $ID.q $ID.all" < /dev/null 2>/dev/null) || true; q=${A%%$'\n'*}
  # lines: "+ path" comes home, "- path" stays, "= text" summary, "! text" what stayed
  A=$(printf '%s\n' "$A" | awk -F'\t' -v back="$BACK" -v only="$ONLY" '
    function under(p, list,  a, n, i) { n = split(list, a, ","); for (i = 1; i <= n; i++) { sub(/\/$/, "", a[i]); if (a[i] != "" && (p == a[i] || index(p, a[i] "/") == 1)) return 1 } return 0 }
    NR > 1 && NF == 2 { l = tolower($2); small = l ~ /\.(txt|md|json|jsonl|csv|tsv|html|log|svg)$/ && $1 <= 1048576; pic = l ~ /\.(png|jpg|gif|wav|mp4)$/; hid = l ~ /\/(cache|\.mac)\//
      y = only != "" ? under($2, only) : (back == "all" || under($2, back) || ((small || pic) && !hid) || l ~ /^shots\/\.mac\/[^\/]*\.tgz$/); print (y ? "+ " : "- ") $2; if (y) { n++; b += $1 } else { k++; c += $1; if (k <= 3) ex = ex " " $2 } }
    END { printf "= %d files, %.1f MB\n", n, b / 1e6; if (k) printf "! %d files, %.1f MB:%s%s\n", k, c / 1e6, ex, (k > 3 ? " ..." : "") }')
  [ ! -f "$S/hold.json" ] || ( PAL_RESULT=1; . tools/_py.sh ) || true      # results come home after a measuring window; the job on the box went on
  printf '%s\n' "$A" | sed -n 's/^- //p' | mark "$L"; fetch "$(printf '%s\n' "$A" | sed -n 's/^+ //p')" || [ $rc != 0 ] || rc=1
  echo "remote.sh: connect $((T1-T0)) s, sync $((T2-T1)) s, queue ${q:-?} s, run $((T3-T2-${q:-0})) s, back $((SECONDS-T3)) s ($(printf '%s\n' "$A" | sed -n 's/^= //p'))" >&2
  # tools/status.sh shows the waits of the last 15 minutes from this: request to start, run, bringing back
  printf '{"when":%s,"kind":"box","who":"%s","wait":%s,"run":%s,"back":%s,"code":%s,"cmd":"%s"}\n' "$(date +%s)" "$L" "$((T2-T0+${q:-0}))" "$((T3-T2-${q:-0}))" "$((SECONDS-T3))" "$rc" "$(printf %s "${*:1:8}" | tr -cd 'A-Za-z0-9 _./=-' | cut -c1-70)" >> "$S/waits.jsonl" || true
  left=$(printf '%s\n' "$A" | sed -n 's/^! //p'); [ -z "$left" ] || [ -n "$ONLY" ] || echo "remote.sh: STAYED ON THE BOX, any copy here is old: $left  Fetch: PAL_LANE=$L tools/remote.sh get <path>. mac.sh run fetches what it is asked to open." >&2
  exit $rc ;;
esac
