# Replays in Build 18

Start a normal match, play, then return to the Play tab. Press **R** when the party panel is closed. Use **Up** and **Down** to choose a recording. **Enter** starts playback. **F** reveals the file in Finder so you can copy a favorite outside the rolling collection.

| During playback | Action |
|---|---|
| C | Cycle between the match camera, an eye-level view, and a third-person orbit controlled by the mouse |
| Space | Pause or resume. At the end, start over |
| Up / Down | Change speed from 0.25× to 8× |
| Left / Right | Move back or ahead ten seconds |
| R | Restart |
| H | Hide or show playback controls |
| Esc | Return to the lobby |

The eye-level camera shows the world from the player's viewpoint without a separate first-person gun rig. Vehicle and transport shots keep their exterior cameras. Backward seeking reconstructs play from the start and takes longer late in a match. Pause and seek mute sound.

## Keeping a game

Recordings stay in `~/Library/Application Support/Palisade/Replays/18` on this Mac. The game retains up to 12 recent recordings and trims older files when the collection grows beyond 1 GB at the start of a match. Save clips you care about separately. Keep a copy of the same game build too.

These files are game data, not movies. Local play records the island match seed, initial teams and outfit, difficulty, player inputs at 60 Hz, inventory commands and markers. The game reruns the simulation to make each new shot. Party play records the snapshots the server sent to this player and inputs. It does not store voice or quick chat. Other players' names may appear in party data. Only open recordings from your own games. Don't upload raw files publicly.

## Capturing a new edit

Run the installed game's executable with a script to export 60 PNG frames per second using Metal. This example uses the newest recording. Insert a `reel down` line before `reel watch` for each older entry. Change the wait times to choose action. All requested shots must fit inside the recording.

```sh
dir=$(mktemp -d)
cat > "$dir/capture.pal" <<'PAL'
reel library
reel watch
reel hide
wait 60
film follow 3
wait 3
reel camera
film eyes 4
wait 4
quit
PAL
"/Applications/PALISADE.app/Contents/MacOS/PALISADE" --film --mute --script "$dir/capture.pal" --size 1920x1080 --out "$dir"
echo "$dir"
```

For a different angle on the same moment, rerun with `reel camera` before the first wait. You can use `orbit 145 0 4 1.2` to direct a custom camera or `orbit off` to restore playback. Leave extra disk space for image sequences.

The smoke test in `crates/pal_app/scripts/replay18.pal` needs a disposable `PALISADE_HOME`, `PALISADE_RECORD=1`, and `--seed 7`. Normal script runs leave the replay library alone.
