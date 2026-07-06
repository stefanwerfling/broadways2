# Backend stack: who serves `/TVC/...`?

## Answer
All `/TVC/user/data/tv/…` endpoints are served by a **single custom C++ application**
built on top of the embedded web server **GoAhead**.

## Process tree
```
/usr/bin/goahead                (2.6 KB, MIPS ELF)
  ├─ is only a bootstrap — contains int violin_main(int, char**)
  └─ dynamically loads:
     /usr/lib/pctv/libgoahead.so     (139 KB) — Embedthis GoAhead HTTP server
     /usr/lib/pctv/libweb_stream.so  (928 KB) — actual business logic
     /usr/lib/pctv/libcopernicus.so  (128 KB) — DVB stack (channel scan, EIT, PMT)
     /usr/lib/pctv/libdvb4u.so       (546 KB) — DVB4U userspace stack
     /usr/lib/pctv/libhotplug.so     ( 84 KB) — USB / DVB hotplug
     /usr/lib/pctv/libplatform.so    ( 83 KB) — MIPS / PCTV platform HAL
     /usr/lib/pctv/libviolin-api.so  (  6 KB) — API interface definitions
     /usr/lib/pctv/libc++-util.so    (472 KB) — C++ utility layer
     /usr/lib/pctv/libc-util.so      ( 64 KB) — C utility layer
```

Internal PCTV project codename: **"violin"** (see the `violin_main` symbol).

## Endpoints in `libweb_stream.so`
Handlers are compiled in. Confirmed with `strings`:
```
/TVC/data/tv/channellists
/TVC/user/data/ir/channellists
/TVC/user/data/tv/channellists
/TVC/user/data/tv/channels
```
Streaming profiles (`/TVC/user/data/profiles/{m3u8,m2ts,mp4,flv,ogv}`) run through the same lib.

## Init
`/etc_ro/rcS` starts the daemon and waits:
```
while ! [ -e /var/run/goahead_inetmon.pid ]; do ... done
```

## Consequence for the retrofit
- **Backend (`libweb_stream.so`) stays untouched**.
- The REST interface is stable and already delivers HLS.
- Only the static frontend files under `/var/www/TVC/` get replaced.
- Our TypeScript frontend in `src/` builds to `dist/` via `npm run build`
  and gets mounted into the firmware image.

## Other web assets
- `/etc_ro/web/cgi-bin/` — CGI slot (empty in this firmware). Not used.
- `/var/www/TVC/.ht.response/pctv_import_upload.cgi` — CGI for import uploads,
  kept as-is from the original.