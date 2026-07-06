# Backend rewrite (Option A) – full replacement

## Goal
Replace `libweb_stream.so` (goahead + PCTV C++) with a self-written HTTP daemon
that talks directly to the kernel's DVB stack. No more dependency on closed-source libs.

## Why it works
The firmware analysis shows:

| Layer | Reality |
|---|---|
| Kernel | Linux **2.6.21** (ancient, but stock) |
| Arch | **MIPS32r2 little-endian**, `libc/ld = uClibc 0.9.33.2` |
| Tuner (HD-S2) | Standard `tda10071.ko` DVB-S/S2 demod + `a8293.ko` LNB controller |
| DVB interface | Standard Linux DVB API v3 under `/dev/dvb/adapter0/{frontend0,demux0,dvr0}` |
| PCTV closed-source | `libweb_stream.so` is "only" a C++ HTTP frontend around V4L2/DVB — nothing magical |

If we bring our own code onto the board that:
1. Talks to `/dev/dvb/adapter0/*` via ioctl,
2. Serves a JSON API + HLS over HTTP,
3. Drives the IR remote via `/dev/lirc0`,
then everything runs without `libweb_stream.so`.

## Language choice: **Rust**
- Small statically linked binaries (musl, panic=abort, strip → ~1–3 MB).
- Deterministic memory layout, no GC pauses in the streaming path.
- The `nix` crate covers ioctl and filesystem access cleanly.
- Standard toolchain support for `mipsel-unknown-linux-musl` (Tier 2 → Tier 3 since 2024, but still buildable).

Fallback if Rust cross-compilation gets too painful: **Zig** or **static C with musl**. Not Go (GC + binary size).

## Cross-compile target
```
CARGO_TARGET   = mipsel-unknown-linux-musl
CPU            = mips32r2
Endianness     = little
libc           = musl (statically linked)  ← independent of uClibc on the Broadway
```

### Toolchain
Two paths:
1. **musl-cross-make** (recommended for Rust):
   ```
   git clone https://github.com/richfelker/musl-cross-make.git
   cd musl-cross-make
   echo 'TARGET = mipsel-linux-musl'      >  config.mak
   echo 'GCC_VER = 11.2.0'                >> config.mak
   echo 'MUSL_VER = 1.2.4'                >> config.mak
   echo 'COMMON_CONFIG += --with-arch=mips32r2 --with-abi=32 --with-float=soft' >> config.mak
   make -j$(nproc)
   sudo make install
   ```
2. A **buildroot** toolchain, if one is already available.

The linker is wired to `mipsel-linux-musl-gcc` via `backend/.cargo/config.toml`.

### Test binary on x86_64
All endpoints must also run on the host (with a mock DVB backend).
That decouples UI / API work from the cross-compile setup.

## Milestones

**M1 — Hello world HTTP** ✅
- Rust project in `backend/`.
- `GET /api/v2/health` → `{"status":"ok","service":"broadwayd","version":"0.1.0"}`.
- Host binary runs (~1.3 MB).

**M2 — Query DVB frontend** ✅
- `nix::ioctl_read!` wrappers for `FE_GET_INFO`, `FE_READ_STATUS`, `FE_READ_SIGNAL_STRENGTH`, `FE_READ_SNR`, `FE_READ_BER`, `FE_READ_UNCORRECTED_BLOCKS`.
- `GET /api/v2/dvb/frontend/0/info` → JSON with frontend caps + type.
- `GET /api/v2/dvb/frontend/0/status` → signal strength / SNR / lock / BER / UNC.

**M3a — Tuning + LNB** ✅
- S2API wrappers: `FE_SET_PROPERTY` with `dtv_property` (packed, 72 B / 76 B depending on pointer size).
- LNB model (universal Ku, C-band) with `intermediate(sat_freq) -> (if, tone_high)`.
- LNB control: `FE_SET_VOLTAGE`, `FE_SET_TONE`, `FE_DISEQC_SEND_MASTER_CMD`.
- DiSEqC 1.0 committed switch (`E0 10 38 <flags>`).
- Delivery systems: DVB-S, DVB-S2, DVB-T, DVB-C, ATSC.
- `POST /api/v2/dvb/frontend/{n}/tune` with JSON body:
  ```json
  {"delivery":"dvb-s2","frequency_hz":11493750000,"symbol_rate_hz":22000000,
   "polarization":"H","modulation":"PSK8","fec":"r2_3","rolloff":"r035"}
  ```
- Waits up to 5 s for lock and returns signal strength / SNR.

**M3b — Channel scan** (next)
- `DemuxDevice` (skeleton in place): `DMX_SET_FILTER` for PAT / SDT / NIT.
- MPEG-TS section parser (PAT → PMT PIDs; SDT → service names; NIT → transponder list).
- `ChannelStore` on `/var/lib/broadway/channels.json`.
- `POST /api/v2/channels/scan` (transponder list), `GET /api/v2/channels`.

**M4 — MPEG-TS stream**
- Pipe the raw stream from `/dev/dvb/adapter0/dvr0` into an HTTP response.
- `GET /api/v2/stream/{channelId}.ts` (chunked transfer).
- Instantly playable in VLC / mpv.

**M5 — HLS muxing on-the-fly**
- Segment generation without FFmpeg (too large for the firmware): our own MPEG-TS segmenter
  that starts a new `.ts` chunk every 2 s and writes a rolling `.m3u8`.
- `GET /api/v2/stream/{channelId}.m3u8`, `GET /api/v2/stream/{channelId}/{seq}.ts`.
- Test criterion: our frontend in `src/` connects without any change.

**M6 — EPG**
- Section filter on PID 0x0012 (EIT), kernel-side filter via `DMX_SET_FILTER`.
- EN 300 468 (DVB-SI) parser for EIT sections.
- `GET /api/v2/epg/current/{channelId}`, `/range`.

**M7 — IR remote**
- Write to `/dev/lirc0` (LIRC protocol).
- `POST /api/v2/ir/send` with `{device, key}`.

**M8 — Recordings**
- Recording control: a thread writes the DVR raw stream to file.
- `POST /api/v2/recordings`, `GET /api/v2/recordings/{id}.ts`.

**M9 — Replace goahead**
- Swap `libweb_stream.so` / `goahead` in `/etc_ro/rcS` for our binary.
- Serve the static files (our `dist/` build from `src/`) under `/var/www/TVC/` from the binary itself.
- Login / session: either minimal (cookie + hashed password in `/etc/broadway/password`) or drop it entirely.

## System integration
```
/usr/bin/broadwayd              <- our Rust binary (~2 MB static)
/etc/broadway/config.toml       <- configuration
/var/lib/broadway/channels.json <- channel store
/var/lib/broadway/recordings/   <- recordings
/var/www/broadway/              <- static frontend (built from src/)
/etc/init.d/broadwayd           <- SysV init script
```

## Limits & pitfalls
1. **Kernel 2.6.21** is old — DVB API v5 (multi-delivery-system) may not be complete.
   We must be able to deal with `struct dvb_frontend_parameters` (v3) and check
   `DTV_DELIVERY_SYSTEM` availability at runtime.
2. **Soft-float**: MIPS32r2 here most likely has no FPU (`--with-float=soft` in the toolchain).
   If we get this wrong the binary crashes on the first `f64` op.
   Check with `strings usr/bin/goahead` whether the soft-float runtime is linked (`__addsf3` etc.).
3. **NAND space**: the new firmware stays around 7 MB. The Rust binary must have
   `strip` + `opt-level=z`.
4. **`/dev/lirc0` is unverified** — the HD-S2 might drive the IR blaster over a GPIO through
   a custom char device. Confirm before M7 starts.
5. **CA / DVB-CI**: the HD-S2 has no CI slot (bare receiver), so CA handling is out of scope. ✓

## Rust project layout
```
backend/
├── Cargo.toml
├── .cargo/config.toml         cross-target + linker
├── rust-toolchain.toml        pinned nightly for Tier 3 if needed
├── build-mips.sh              convenience wrapper
├── README.md                  how to build, how to deploy
└── src/
    ├── main.rs                bootstrap + server loop
    ├── config.rs              env / file configuration
    ├── dvb/
    │   ├── mod.rs             high-level API
    │   ├── ioctls.rs          raw ioctl definitions (DVB v3 + S2API + demux)
    │   ├── frontend.rs        FrontendDevice — info/status/tune/LNB/DiSEqC
    │   ├── lnb.rs             LNB model
    │   ├── tune.rs            TuneParams + DTV enum conversions
    │   └── demux.rs           DemuxDevice (M3b skeleton)
    └── api/
        ├── mod.rs             router
        ├── health.rs          M1
        ├── frontend.rs        M2
        └── tune.rs            M3a
```