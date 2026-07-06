# Claude guidance for `broadways2`

Persistent context for any Claude agent working in this repo. Read this
before touching code.

## What this project is

Community reverse-engineering + retrofit of the **PCTV Broadway HD-S2 / 2T**,
an early-2010s DVB-S2 network TV receiver from Hauppauge / PCTV Systems.

- The vendor abandoned the product: last firmware is `V3.3.1424` from 2014,
  and their download infrastructure is offline. Everything we do here has
  to work without vendor updates.
- The device's built-in web UI is Flash-based (Flowplayer 3.2.10) and has
  been unusable in modern browsers since Flash's 2020 retirement. Bringing
  it back is the point of this repo.

Read `README.md` and `doc/notes/01_firmware_analysis.md` for the full picture.

## Repo layout at a glance

```
firmware/                Vendor firmware binary + extracted rootfs
doc/notes/               Reverse-engineering + rewrite notes (four docs)
src/                     TypeScript + hls.js frontend (Vite)
backend/                 Rust daemon (broadwayd), progressively replaces libweb_stream.so
memory/                  Claude's persistent memory for this project
```

Two coexisting strategies:
- **A — retrofit**: only replace static assets under `/var/www/TVC/` in the
  firmware; keep the vendor backend (`goahead` + `libweb_stream.so`). See
  `doc/notes/02_retrofit_plan.md`.
- **B — rewrite**: replace the vendor backend with our Rust daemon that
  talks straight to `/dev/dvb/adapter0/*` via ioctl. See
  `doc/notes/04_backend_rewrite.md` for the M1–M9 milestone list.

The frontend in `src/` is shared between both strategies.

## Language & style

- **All committed content — code, comments, error strings, docs, UI
  strings — is in English.** Conversation with the user may be in German;
  files must not. This is recorded in `memory/feedback_english_code.md`.
- Don't add emojis unless the user explicitly asks.
- Comments should explain the *why*, not the *what*. Skip obvious
  narration. Keep them short — one line if possible.
- No trailing "here's what I did" summaries in file content; leave those
  for the chat.

## Target hardware constraints

Whenever you touch backend code, remember what it will eventually run on:
- **MIPS32r2 little-endian**, `libc/ld = uClibc 0.9.33.2`, kernel 2.6.21.
- Cross-compile target: `mipsel-unknown-linux-musl` (Tier 3 → build-std, nightly).
- Free rootfs space is ~1 MB after removing legacy assets — keep binaries
  small (`opt-level = "z"`, `panic = "abort"`, `strip = "symbols"`).
- No FPU: build with `--with-float=soft`. Watch for accidental `f32`/`f64`
  ops in performance paths.
- DVB devices: `/dev/dvb/adapter0/{frontend0,demux0,dvr0}`.
  DVB API v3 struct is present; S2API is backported.

## Build commands

Frontend:
```
npm install
npm run dev          # Vite dev server on :5173, proxies /TVC/* to $BROADWAY_HOST
npm run build        # → dist/, ~530 KB gzipped 164 KB
npm run typecheck    # tsc --noEmit
```

Backend (host):
```
cd backend
cargo run                # listens on 0.0.0.0:8080
cargo build --release    # host binary in target/release/broadwayd
cargo clippy             # lints
```

Backend (MIPS cross-build) — see `backend/README.md`:
```
cd backend
./build-mips.sh release  # → target/mipsel-unknown-linux-musl/release/broadwayd (~1–3 MB)
```

Prerequisites for MIPS build (one-time):
- `rustup toolchain install nightly --component rust-src`
- `musl-cross-make` installed with `mipsel-linux-musl-gcc` on PATH.

## Firmware toolbox

- **Extract**: the vendor SquashFS uses a non-standard `shsq` magic and LZMA
  compression. Patch the first four bytes and use `sasquatch` (built from
  `github.com/devttys0/sasquatch`) to unpack.
- **Rebuild**: `mksquashfs` (same sasquatch build) with LZMA + block size
  65536, then swap the magic back, then wrap in a `mkimage` uImage header
  matching the original layout (arch=mips, comp=lzma, addr=0x80000000,
  entry=0x80257000).
- **Never** flash without verifying the CRCs — a wrong image bricks the
  device unless serial console recovery is set up.

Full recipe in `doc/notes/01_firmware_analysis.md` and `02_retrofit_plan.md`.

## API contract (as of M3a)

The Rust backend exposes:
```
GET  /api/v2/health                          # M1
GET  /api/v2/dvb/frontend/{n}/info           # M2
GET  /api/v2/dvb/frontend/{n}/status         # M2
POST /api/v2/dvb/frontend/{n}/tune           # M3a — JSON body, see backend/README.md
```

The legacy vendor endpoints under `/TVC/user/data/...` remain the source of
truth for the frontend right now — the Rust backend gradually mirrors them.

## Things to know before making changes

- Rust source uses `#[repr(C, packed)]` for kernel structs. Take pointers
  to whole structs, not to their inner fields, to stay within the packed
  struct rules.
- The DVB S2API `dtv_property` struct size depends on pointer width (72 B
  on 32-bit MIPS, 76 B on 64-bit x86). The `DTV_PROPERTY_UNION_SIZE`
  constant handles both via `cfg(target_pointer_width)`.
- The frontend's stream logic already understands `mode=m3u8`; hls.js is
  the only thing missing on the vendor side. Keep the backend's URL shape
  compatible so we don't have to change both ends together.
- Backend endpoints must degrade gracefully on the host (no `/dev/dvb`
  present → HTTP 503, not a panic). This keeps host iteration painless.

## When adding milestones

Track the M-numbered plan in `doc/notes/04_backend_rewrite.md`. When a
milestone finishes:
1. Update the endpoint list in `backend/README.md`.
2. Mark the milestone with ✅ in `doc/notes/04_backend_rewrite.md`.
3. Extend `README.md` "Quick start" if a new user-visible entry point
   appears.

Don't blow up the frontend TypeScript surface just because the backend
grows — keep DTOs small and typed in `src/types.ts`.