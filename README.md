# broadways2

Community project to bring the **PCTV Broadway HD-S2 / 2T** (SAT / DVB-S2 network
TV receiver, sold by Hauppauge / PCTV Systems) back to life on modern browsers.

## Status of the vendor

**The manufacturer has abandoned the product.**

- Last official firmware: `Broadway_V3.3.1424` from **2014-10-23**.
- The PCTV Systems download site (`pctvsystems.com`) is offline.
- The former CDN mirror (`hauppauge.lightpath.net`) does not respond.
- The FTP server (`ftp.pctvsystems.com`) is unreachable.
- Only the Hauppauge English support page still lists the device with the same
  2014 firmware — no updates since.

That means:
- No fixes will come from the vendor.
- The stock web UI is built on **Flowplayer 3.2.10 (Flash)**, which no browser
  has supported since the end of 2020 — hence the "streaming broken in the
  browser" complaint that motivated this repo.
- VLC direct playback drops after a while because the browser used to hold a
  keep-alive session open that the current UI can no longer maintain.

## What this repo contains

| Path | Purpose |
|---|---|
| `firmware/` | Original vendor firmware `Broadway_V3.3.1424_2014-10-23.bin` (7.4 MB) — mirrored from touslesdrivers.com because the vendor CDN is dead. |
| `firmware/extracted/` | uImage header stripped, LZMA kernel isolated, SquashFS v3 (non-standard `shsq` magic) extracted with `sasquatch`. Contains the full read-only root FS for analysis. |
| `doc/notes/` | Reverse-engineering notes: firmware layout, retrofit plan, backend stack, full backend rewrite plan (M1–M9). |
| `src/` | Modern **TypeScript + hls.js** frontend that talks to the Broadway REST API and plays HLS in Chrome / Firefox / Edge / Safari. Built with Vite. |
| `backend/` | **Rust daemon (`broadwayd`)** that will progressively replace the closed-source `libweb_stream.so`. Speaks directly to `/dev/dvb/adapter0/*` via ioctl. Currently at M3a (tuning + LNB). |

## Two strategies in one repo

**Strategy A — minimal retrofit**
Keep the vendor `goahead` + `libweb_stream.so`, replace only the static Flash UI
under `/var/www/TVC/` with our HTML5 build. Details in
`doc/notes/02_retrofit_plan.md`.

**Strategy B — full backend rewrite**
Replace `libweb_stream.so` with our own Rust daemon that owns tuning, PSI parsing,
HLS muxing and IR. Details and milestones in `doc/notes/04_backend_rewrite.md`.

The two strategies share the same frontend (`src/`).

## Quick start

### Frontend (Vite + TypeScript, host dev)
```
npm install
BROADWAY_HOST=http://192.168.1.42 npm run dev
# → http://localhost:5173, /TVC/* proxied to your Broadway
```

Production build for embedding into the firmware:
```
npm run build         # writes dist/ (~530 KB, hls.js bundled)
```

### Backend (Rust, host dev)
```
cd backend
cargo run             # listens on 0.0.0.0:8080
curl http://localhost:8080/api/v2/health
```

Cross-compile for the Broadway (MIPS32r2 LE, musl-static): see
[`backend/README.md`](backend/README.md).

### Firmware analysis
The extracted root FS at `firmware/extracted/rootfs/` is a full Linux 2.6.21 /
uClibc 0.9.33 / MIPS32r2 system. Web assets live under `/var/www/TVC/`; the
custom C++ server binary is `/usr/bin/goahead` linking against
`/usr/lib/pctv/libweb_stream.so`. See `doc/notes/03_backend_stack.md`.

## Hardware background

| Chip | Role |
|---|---|
| Ralink RT2880 SoC | MIPS32r2 host CPU + Wi-Fi |
| NXP TDA10071 | DVB-S / DVB-S2 demodulator |
| Allegro A8293 | LNB power / voltage / tone controller |
| Auvitek AU8522 | Optional NTSC / analog decoder |

The DVB stack in the kernel is stock Linux (`tda10071.ko`, `a8293.ko`, DVB API v3
with an S2API backport), which is what makes strategy B feasible.

## Legal / license

This repo contains reverse-engineering notes and clean-room client code for
interacting with hardware the user already owns. The vendor firmware binary is
mirrored under `firmware/` for archival, as the original download servers are
offline; if you are the copyright holder and object, open an issue.

New code in this repo (frontend and backend) is licensed under the terms in
[`LICENSE`](LICENSE).

## References

- Vendor legacy support page (still online, EN):
  <https://hauppauge.com/pages/support/support_broadway.html>
- Community Kodi PVR add-on for the same device:
  <https://github.com/kodi-pvr/pvr.pctv>
- Original firmware download mirror used here:
  <https://www.touslesdrivers.com/index.php?v_page=23&v_code=43075&v_langue=en>