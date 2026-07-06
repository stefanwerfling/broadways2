# Broadway HD-S2 – Firmware analysis 3.3.1424

## File
- Original: `firmware/Broadway_V3.3.1424_2014-10-23.bin`
- Size: 7,790,592 bytes
- SHA256: `df56e62dbf6d6a2b9cf39751162e09298c3f7117183fef3f0d50e972c44865c1`
- Source: `https://fichiers.touslesdrivers.com/43075/Broadway_V3.3.1424_2014-10-23.bin`

## Layout (binwalk)
| Offset (dec / hex) | Size | Content |
|---|---|---|
| 0 / 0x0 | 64 B | u-boot uImage header (magic `27051956`, header CRC `BFD315EA`) |
| 64 / 0x40 | 851,904 B | LZMA-compressed Linux kernel (uncompressed 2,558,696 B) |
| 851,968 / 0xD0000 | 6,936,741 B | **SquashFS v3.0**, LZMA-compressed, non-standard magic `shsq` |

Load address: `0x80000000`, entry: `0x80257000`, arch: MIPS, OS: Linux.

## Root FS extraction
The stock `unsquashfs` (Ubuntu 22.04, squashfs-tools 4.5) fails at two points:
1. The magic has swapped byte-pairs (`shsq` instead of `hsqs`). Fix — reorder the first 4 bytes:
   ```python
   d = open('rootfs.squashfs','rb').read()
   open('rootfs.patched.squashfs','wb').write(bytes([d[1],d[0],d[3],d[2]]) + d[4:])
   ```
2. Compression is LZMA (not zlib). `unsquashfs` from squashfs-tools ≥4 only handles zlib for v3.0. Solution: build **sasquatch** (the devttys0 fork of squashfs-tools-4.3) from source.

Working commands:
```
git clone --depth 1 https://github.com/devttys0/sasquatch.git /tmp/sasquatch
curl -sSL -o /tmp/sasquatch/squashfs4.3.tar.gz \
  https://downloads.sourceforge.net/project/squashfs/squashfs/squashfs4.3/squashfs4.3.tar.gz
cd /tmp/sasquatch && tar -xzf squashfs4.3.tar.gz
cd squashfs4.3 && patch -p0 < ../patches/patch0.txt
cd squashfs-tools
sed -i 's/^LZO_SUPPORT = 1/LZO_SUPPORT = 0/' Makefile        # no liblzo2-dev needed
sed -i 's/-Wall -Werror/-Wall -fcommon -Wno-error/' Makefile # newer GCC
make -j$(nproc)
./sasquatch -d rootfs rootfs.patched.squashfs
```

## Root FS structure (excerpt)
```
/bin /sbin /usr /lib /etc /etc_ro /var
/var/www/TVC/                     ← web interface
/etc_ro/web                       ← read-only web config
```
850 inodes, 598 files, 141 directories, 111 symlinks.

## Web interface (`/var/www/TVC/`)
Three UI variants:
- `ui/` – desktop full view
- `uiCompact/` – mobile / compact
- `uiTV/` – focused TV view

Each variant has its own minified main JS (`ui-1.0.0.min.js`, `uiCompact-1.0.0.min.js`, `uiTV-1.0.0.min.js`).

## Backend REST API (already present)
- `/TVC/Resource?type=…` – logos and assets
- `/TVC/Preview` – preview images
- `/TVC/admin/data/config` – configuration
- `/TVC/admin/log` – logs
- `/TVC/user/data/ir/action/{id}/sendsequence` – IR remote
- `/TVC/user/data/gallery/video/` – recordings
- **`/TVC/user/data/profiles/m3u8`** – **HLS stream (HTML5-capable!)**
- `/TVC/user/data/profiles/m2ts` – MPEG-TS
- `/TVC/user/data/profiles/mp4` – MP4
- `/TVC/user/data/profiles/flv` – Flash Video
- `/TVC/user/data/profiles/ogv` – Ogg-Theora

## Root cause "streaming no longer works"
The HTML pages load **Flowplayer 3.2.10** — an SWF-based Flash player.
Adobe retired Flash at the end of 2020; no modern browser will load SWF anymore.

`ui-1.0.0.min.js` contains:
```js
hasM3U8VideoSupport = function(){
  Default._hasM3U8VideoSupport = Detect.isApple();
  return Default._hasM3U8VideoSupport;
};
```
→ Only Apple devices get the HLS branch. Chrome/Firefox/Edge fall back to Flowplayer/Flash → dead.

## VLC drop-out
When Flash used to run in the browser it kept a keep-alive session open to the Broadway.
Once Flash stopped loading, that session times out server-side, and the VLC direct stream
(which often shares the same session) drops with it.