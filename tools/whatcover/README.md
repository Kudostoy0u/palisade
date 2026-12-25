# What Cover?

25.2 seconds at 60 fps. Choreographed Build 17 sandbox captures with editorial effects, separate square framing and an independent stereo mix. The Sound WAVs are source takes. The edit also uses effects from the game audio bank.

Run from the repo root on macOS with Build 17 installed in dist, system fonts including Impact and DIN Alternate Bold, Python 3 and FFmpeg with libx264. Allow about 10 GB of temporary space. Recaptures can differ with engine changes.

```bash
set -e
root="$PWD"
dir=$(mktemp -d)
echo "$dir"
mkdir -p "$dir/frames"
for n in a b c d e; do
  PALISADE_HOME="$dir/profile" "dist/PALISADE Build 17.app/Contents/MacOS/PALISADE" --film --script "tools/whatcover/$n.pal" --mute --seed 7 --size 1920x1080 --out "$dir/frames"
done
cd "$dir"
python3 -m venv venv
venv/bin/pip install numpy opencv-python-headless Pillow
venv/bin/python "$root/tools/whatcover/cut.py"
venv/bin/python "$root/tools/whatcover/cut.py" square
venv/bin/python "$root/tools/whatcover/mix.py"
for w in 1080 1920; do
  ffmpeg -i "film$w.mp4" -i mix.wav -map 0:v:0 -map 1:a:0 -c:v copy -c:a aac -af volume=-2.5dB -b:a 256k -movflags +faststart -metadata title="PALISADE | What Cover?" "master$w.mp4"
done
```

The 1080 master is square. The 1920 master is widescreen. Copy both masters out before clearing the temporary directory.
