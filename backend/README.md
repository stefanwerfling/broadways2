# broadwayd

Rust-based HTTP+HLS backend for the PCTV Broadway HD-S2 / 2T.
Replaces `libweb_stream.so` incrementally (see `doc/notes/04_backend_rewrite.md`).

## Prerequisites (host, x86_64)

```
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Nightly is needed for the MIPS cross-build (Tier-3 target, build-std):
rustup toolchain install nightly --component rust-src
```

Host build for iteration:

```
cd backend
cargo run
# ↳ listens on 0.0.0.0:8080
curl http://localhost:8080/api/v2/health
```

On the host there is no `/dev/dvb/adapter0` — DVB endpoints respond with `503`.

## Cross-compile for the Broadway (MIPS32r2 LE, uClibc)

### Toolchain via musl-cross-make (one-time, ~30 min build)
```
git clone https://github.com/richfelker/musl-cross-make.git
cd musl-cross-make
cat > config.mak <<'EOF'
TARGET  = mipsel-linux-musl
GCC_VER = 11.2.0
MUSL_VER = 1.2.4
COMMON_CONFIG += --with-arch=mips32r2 --with-abi=32 --with-float=soft
EOF
make -j"$(nproc)"
sudo make install                       # installs into /usr/local
```

Then:
```
cd backend
./build-mips.sh release
# → target/mipsel-unknown-linux-musl/release/broadwayd  (~1–3 MB)
```

### Push to the board (until the firmware rebuild is done)
```
scp target/mipsel-unknown-linux-musl/release/broadwayd root@broadway.local:/tmp/
ssh  root@broadway.local /tmp/broadwayd
```

## API (WIP — milestones in `doc/notes/04_backend_rewrite.md`)

- `GET /api/v2/health` — liveness (M1)
- `GET /api/v2/dvb/frontend/{n}/info` — frontend capabilities (M2)
- `GET /api/v2/dvb/frontend/{n}/status` — signal strength / SNR / lock (M2)
- `POST /api/v2/dvb/frontend/{n}/tune` — LNB + DiSEqC + S2API tuning (M3a)

### Example: Astra 19.2°E, Das Erste HD (11493.75 MHz H, 22000 kBaud, DVB-S2 8PSK 2/3)

```
curl -X POST http://broadway.local:8080/api/v2/dvb/frontend/0/tune \
  -H 'Content-Type: application/json' \
  -d '{
    "delivery": "dvb-s2",
    "frequency_hz": 11493750000,
    "symbol_rate_hz": 22000000,
    "polarization": "H",
    "modulation": "PSK8",
    "fec": "r2_3",
    "rolloff": "r035"
  }'
# {"accepted":true,"has_lock":true,"signal_strength_pct":76,"snr_pct":58}
```

Next up: channel scan (M3b), MPEG-TS stream (M4), HLS muxer (M5), EPG (M6), IR (M7).

## Configuration
Environment variables:
- `BROADWAYD_BIND` (default `0.0.0.0:8080`)
- `BROADWAYD_DVB_ADAPTER` (default `0`)
- `RUST_LOG` (default `info`)

## Layout
```
src/
├── main.rs                bootstrap + server loop
├── config.rs              env config
├── error.rs               ApiError → HTTP status
├── api/
│   ├── mod.rs             router
│   ├── health.rs          M1: /health
│   ├── frontend.rs        M2: GET /dvb/frontend/{n}/{info,status}
│   └── tune.rs            M3a: POST /dvb/frontend/{n}/tune
└── dvb/
    ├── mod.rs             path helper
    ├── ioctls.rs          raw Linux DVB API (v3 + S2API + demux)
    ├── frontend.rs        FrontendDevice: info/status/tune/LNB/DiSEqC
    ├── lnb.rs             LNB model (universal Ku etc.)
    ├── tune.rs            TuneParams + DTV conversion
    └── demux.rs           DemuxDevice (skeleton for the M3b scan)
```