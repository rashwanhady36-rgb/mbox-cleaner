---
name: verify-video
description: "Record a video of mbox-cleaner working, from mbox file to Gmail search. Use when asked for a video, a demo or a visual proof that it works."
---

# Video of it working

Drives the release build in a real terminal, then turns what the terminal showed into a
captioned MP4. For pass or fail checks use `verify-mbox-cleaner`; a video is for a person to watch.

## Run
From the repository root:
```
.claude/skills/verify-video/scripts/record.sh
```
Needs `cargo`, `tmux`, `ffmpeg` (with libx264), `node` and its `playwright` package.
If `playwright` is installed globally, set `NODE_PATH=$(npm root -g)`.

## Result
`target/verify/video-<date-time-pid>/demo.mp4`, about 45 seconds. Send the person that file.
Each run uses its own temporary folder and tmux server, and removes both.

## Before sending it
- The script stops if an expected screen never appears, so a failed run makes no video.
- Look at a few frames in `frames/` and check that the captions still match the screen.
- Say what it is: real terminal output redrawn with captions, made-up mail, nothing run in Gmail.

## Changing it
The steps are in `scripts/tour.sh`: `type_cmd` types a command, `key` presses a key,
`see` waits for text, `shot "caption" seconds` keeps the frame. For one change, write the
same kind of steps in `showcase/<branch>/demo.sh` and pass that file to `record.sh`.

Use only `tests/fixtures/sample.mbox`. A video shows senders and subjects, so never record
real mail, and never commit `target/`.
