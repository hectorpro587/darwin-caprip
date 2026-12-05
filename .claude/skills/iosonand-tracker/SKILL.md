---
name: iosonand-tracker
description: Record the Darwin port on the iOSOnAnd tracker (hackios.appaiproxy.com): register the repo and device, set honest area states, record lineage and GPU details, and upload proof media only after asking.
---

# iOSOnAnd tracker

Use the tracker CLI at `~/.local/share/iosonand/cli.mjs` with the portable Node at
`~/.local/opt/node-v22.14.0-linux-x64/bin/node`. Always set
`TRACKER_URL=https://hackios.appaiproxy.com`.

Before the first command, read the CLI and check its hash:

```sh
sha256sum ~/.local/share/iosonand/cli.mjs
# expected on this machine:
# 3a9e6fa328df28b0227c047de01ac5c833464cf934ee26a75d7c2c6d9326cbe4
```

If the hash differs, read the file first and tell the user before running it. Never commit
`cli.mjs`, tokens, `TRACKER_QUEUE.md`, or any `.env*` file.

## Login

```sh
export TRACKER_URL=https://hackios.appaiproxy.com
export NODE="$HOME/.local/opt/node-v22.14.0-linux-x64/bin/node"
export CLI="$HOME/.local/share/iosonand/cli.mjs"

"$NODE" "$CLI" whoami
```

If not logged in, use `login` (GitHub gist proof through `gh`) or a scoped `TRACKER_TOKEN`
provided outside the chat. Never print a token. Never ask the user to paste one into the chat.

## Register the repo and device

Only after the repo is pushed and its URL exists:

```sh
"$NODE" "$CLI" repo-add OWNER/REPO --new-device "moto g(30)" \
  --model caprip --soc "Snapdragon 662 (SM6115)"

"$NODE" "$CLI" repo-lineage OWNER/REPO \
  --base oosexgang/hakios-xnu-kernel --relation derived-from --note "..."

"$NODE" "$CLI" repo-lineage OWNER/REPO \
  --base oosexgang/xnu-opencore --relation uses --note "..."
```

`repo-add --new-device` prints the device slug. Use that slug for every later command. For this
port the slug is **`moto-g-30`** and the repo is **`hectorpro587/darwin-caprip`**.

## Honest states

States: `works`, `broken`, `in-progress`, `unknown`.

- `works`: a log, photo or video from the phone shows it.
- `in-progress`: work has started, nothing proven yet.
- `broken`: it worked and now does not.
- `unknown`: not tried.

Never mark an area `works` from a build, a host test or a QEMU run. Mention host verification in
the detail instead.

```sh
"$NODE" "$CLI" status-set <slug> boot in-progress \
  --detail "port started; caprip-aware loader/kernel not booted yet" \
  --source <commit URL or log URL>
```

Use `--version "iOS 27.2"` when the claim is about a specific Darwin build, and `--os ios`
(the default). Add `--photo FILE` only after the media rule below.

## GPU records

```sh
"$NODE" "$CLI" gpu-set <slug> --method gles --stack "Mesa freedreno -> ..." \
  --fps 36-49 --fps-note "..." --detail "..." --source <URL>
```

The Adreno 610 has no GMU. Do not copy an A660/GMU record from another phone.

## Media

**Ask before every upload.** Show the exact file, size and caption first. Confirm that the frame
shows no serial, IMEI, account, notification, location or vendor file. Then:

```sh
"$NODE" "$CLI" update <slug> FILE --text "what changed" --area boot
# or
"$NODE" "$CLI" media-upload FILE --device <slug> --area boot --caption "..."
```

Never upload firmware, Apple files, IPSWs, full logs with personal data, or a photo of a screen
that shows any of those.

## Preferences

Ask once for `updates` and `posts` (`auto`, `ask`, `off`). Store them outside the repo at
`~/.config/iosonand/agent-prefs.json`:

```json
{"updates":"ask","posts":"ask"}
```

- `ask`: show the exact command and detail, wait for a yes.
- `auto`: run after a proof, then report what changed.
- `off`: list what could be updated, never write.

## Offline

If the tracker is unreachable:

```sh
"$NODE" "$CLI" queue status-set <slug> boot in-progress --detail "..." --source "..."
"$NODE" "$CLI" flush
```

`TRACKER_QUEUE.md` is gitignored. Do not commit it.
