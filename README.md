# PALISADE

A battle royale for Apple silicon Macs. Drop onto the Shoals, build cover, knock down a rival’s fort and outrun the Squall. Play solo against bots or invite friends to a party.

**[Download PALISADE • Build 18 beta for Mac](https://github.com/Kudostoy0u/palisade/releases/download/build-18/PALISADE-18-Mac.dmg)**  
Apple silicon (M1 or newer) · macOS 14 or later · [Release notes and SHA-256](https://github.com/Kudostoy0u/palisade/releases/tag/build-18)

![The Shoals](art/loading/pier_run.jpg)

## Install

1. Download the **DMG** above. The source archives on GitHub are for developers.
2. Open the DMG and drag **PALISADE** into **Applications**. Eject the disk image.
3. Open **Applications → PALISADE**. Choose **Solo** and press **Play** for an offline match.

### If your Mac can’t verify the app

This beta has not been notarized by Apple. If macOS says it can’t verify that PALISADE is free of malware, first check that you downloaded the official release and trust its source. Compare the SHA-256 with the release page by running `shasum -a 256 ~/Downloads/PALISADE-18-Mac.dmg` in Terminal.

After trying to open the app, go to **System Settings → Privacy & Security**, scroll to **Security**, click **Open Anyway** beside PALISADE and confirm **Open**. This exception applies to this app. If the checksum differs or macOS reports damage or malware, stop and delete the download. [Apple’s guide to opening Mac apps](https://support.apple.com/en-us/102445)

## Play with friends

Both players should install Build 18 and open **Play with friends**. Use different display names. Start a party, enter your friend’s exact username in **Add friend** and have them accept. Invite them from your friends list, use quick chat and ready up together. The leader starts the match.

- Presence is opt-in. Both players need to be connected for name lookup. Names are display names and can be duplicated. Use a party code if the name is ambiguous.
- Friendships are saved on this Mac. Changing Macs or clearing local data can remove them.
- The US East beta host has room for two simultaneous matches with up to 24 combatants each, including bots. If both are occupied, try again later. Networks that block outbound UDP 7177 may prevent a connection.
- Joining online shares your display name and game activity with other players. Keep identifying information out of your name and chat.

## Watch your games

On the Play tab, close the party panel and press **R**. Use the arrow keys and **Enter** to pick a recording. Press **C** to switch between follow, eye-level and orbit cameras, **H** for a clean frame and **Space** to pause. Left and right jump ten seconds. Up and down change playback speed.

Press **F** in the library to find a recording in Finder. Copy favorites out of the rolling library before the game clears old matches. Keep the matching version of the app. See [recording limits and cinematic capture](docs/REPLAYS.md).

## Locker

Try Sunbreak and Breaker on the coast, Undertow in a skeleton suit and Halocline in dive gear. Fetch has a revised face.

| Sunbreak | Breaker |
|:--:|:--:|
| ![Sunbreak in the lobby](docs/build18/sunbreak.png) | ![Breaker in the lobby](docs/build18/breaker.png) |
| **Undertow** | **Halocline** |
| ![Undertow in the lobby](docs/build18/undertow.png) | ![Halocline in the lobby](docs/build18/halocline.png) |

## Build from source

Use Xcode command line tools and Rust on Apple silicon. Install the beta first for the precomputed art packs. Run `bash tools/build18.sh` from the checkout. The script builds both the game and match server and writes an ad-hoc signed app under `dist/`. Set `PALISADE_BASE` to the unpacked app path if it is outside Applications. [Hosting a separate lobby](tools/lobby18/README.md)

Copyright © 2026 Kudostoy0u. All rights reserved. Public source is provided for reading. [Third-party notices](THIRD_PARTY_NOTICES.txt)
