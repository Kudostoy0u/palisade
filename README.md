# PALISADE

A battle royale for Apple silicon Macs. Drop onto the Shoals, build cover, knock down a rival’s fort and outrun the Squall. Play solo against bots or invite friends to a party.

**[Download PALISADE • Build 18 beta for Mac](https://github.com/Kudostoy0u/palisade/releases/download/build-18/PALISADE-18-Mac.dmg)**  
Apple silicon (M1 or newer) · macOS 14 or later · [Release notes and SHA-256](https://github.com/Kudostoy0u/palisade/releases/tag/build-18)

https://github.com/user-attachments/assets/54a317f2-ee2c-43f0-b556-eba9afc70926

## Install

1. Download the **DMG** above. The source archives on GitHub are for developers.
2. Open the DMG and drag **PALISADE** into **Applications**. Eject the disk image.
3. Open **Applications → PALISADE**. Choose **Solo** and press **Play** for an offline match.

### If your Mac can’t verify the app

This beta has not been notarized by Apple. If macOS says it can’t verify that PALISADE is free of malware, first check that you downloaded the official release and trust its source. Compare the SHA-256 with the release page by running `shasum -a 256 ~/Downloads/PALISADE-18-Mac.dmg` in Terminal.

After trying to open the app, go to **System Settings → Privacy & Security**, scroll to **Security**, click **Open Anyway** beside PALISADE and confirm **Open**. This exception applies to this app. If the checksum differs or macOS reports damage or malware, stop and delete the download. [Apple’s guide to opening Mac apps](https://support.apple.com/en-us/102445)

## Build from source

Use Xcode command line tools and Rust on Apple silicon. Install the beta first for the precomputed art packs. Run `bash tools/build18.sh` from the checkout. The script builds both the game and match server and writes an ad-hoc signed app under `dist/`. Set `PALISADE_BASE` to the unpacked app path if it is outside Applications. [Hosting a separate lobby](tools/lobby18/README.md)

Copyright © 2026 Kudostoy0u. All rights reserved. Public source is provided for reading. [Third-party notices](THIRD_PARTY_NOTICES.txt)
