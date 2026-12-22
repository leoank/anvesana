#!/usr/bin/env bash
# RUN-20261209-sj8xjy for EXP-20261209-s25qna: do curiosity's fetches from YouTube's video
# servers (*.googlevideo.com) fail, without a browser? YouTube fails in Brave and Firefox, also
# with hardware decoding off, and sooner after a seek: a seek fetches a new byte range.
#
# yt-dlp resolves one public video's VP9 and AV1 streams to googlevideo URLs; curl then fetches
# 1-MB ranges at ten offsets across each stream (as seeks do), over HTTP/2 and HTTP/1.1, and
# records status, bytes, time, the server's IP and curl's error. Also: DNS answers for the
# hosts, and the TLS certificate issuer seen for them (a TLS-inspecting middlebox would show).
#
# On curiosity, from the repo root (no sudo):  notes/runs/RUN-20261209-sj8xjy/run.sh
# VIDEO=<id or URL> picks another video (default: a long public one).
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
video=${VIDEO:-https://www.youtube.com/watch?v=aqz-KE-bpKQ}   # Big Buck Bunny 4K, 10 min

pkgs='(builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.aarch64-linux'
ytdlp=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.yt-dlp")/bin/yt-dlp
curl=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.curl.bin")/bin/curl
openssl=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.openssl.bin")/bin/openssl
dig=$(nix build --no-link --print-out-paths --impure --expr "$pkgs.dig.dnsutils")/bin/dig

{ echo "video $video"; "$ytdlp" --version; "$curl" --version | head -1; date -u; ip -br addr
  ip route get 142.250.0.1; cat /etc/resolv.conf; } > "$out/env.txt" 2>&1

# The streams: VP9 (248/313) and AV1 (399/401), video only, as YouTube serves them.
"$ytdlp" -J --no-warnings "$video" > "$out/formats.json" 2> "$out/ytdlp.log" || { echo "yt-dlp failed, see ytdlp.log" >&2; exit 1; }
python3 -I - "$out/formats.json" > "$out/streams.txt" <<'EOF'
import json, sys
d = json.load(open(sys.argv[1]))
for want in ("vp9", "av01"):
    fs = [f for f in d["formats"] if (f.get("vcodec") or "").startswith(want) and f.get("filesize") and f.get("url")]
    fs.sort(key=lambda f: f.get("height") or 0)
    if fs:
        f = fs[-1]
        print(f"{want}-{f['height']}p", f["filesize"], f["url"])
EOF
cut -d' ' -f1,2 "$out/streams.txt"

: > "$out/fetches.jsonl"
while read -r name size url; do
  host=$(python3 -I -c 'import sys, urllib.parse; print(urllib.parse.urlparse(sys.argv[1]).hostname)' "$url")
  { echo "== $host"; "$dig" +short "$host" A; "$dig" +short "$host" AAAA; } >> "$out/dns.txt" 2>&1
  echo | "$openssl" s_client -connect "$host:443" -servername "$host" 2>/dev/null \
    | "$openssl" x509 -noout -issuer -subject -dates >> "$out/tls.txt" 2>&1 || echo "s_client failed for $host" >> "$out/tls.txt"
  for proto in --http2 --http1.1; do
    for i in 0 1 2 3 4 5 6 7 8 9; do
      start=$(( size * i / 10 )); end=$(( start + 1048575 ))
      rc=0
      res=$("$curl" -sS "$proto" -o /dev/null -r "$start-$end" --max-time 30 \
        -w '%{http_code} %{size_download} %{time_total} %{remote_ip} %{http_version}' "$url" 2>"$out/curl.err") || rc=$?
      python3 -I -c 'import json,sys; c,b,t,ip,v=(sys.argv[5].split()+["","","","",""])[:5]; print(json.dumps({"stream":sys.argv[1],"proto":sys.argv[2],"offset_pct":int(sys.argv[3])*10,"curl_exit":int(sys.argv[4]),"status":c,"bytes":b,"secs":t,"ip":ip,"http":v,"error":open(sys.argv[6]).read().strip()}))' \
        "$name" "${proto#--}" "$i" "$rc" "$res" "$out/curl.err" >> "$out/fetches.jsonl"
      tail -1 "$out/fetches.jsonl"
    done
  done
done < "$out/streams.txt"
rm -f "$out/curl.err"
# The URLs are signed and expire; drop them from what is kept.
sed -i -E 's#https://[^ ]+#<url>#' "$out/streams.txt"
python3 -I - "$out/formats.json" <<'EOF'
import json, sys
p = sys.argv[1]; d = json.load(open(p))
keep = {"id": d.get("id"), "title": d.get("title"), "duration": d.get("duration"),
        "formats": [{k: f.get(k) for k in ("format_id", "vcodec", "acodec", "height", "filesize", "protocol")} for f in d["formats"]]}
json.dump(keep, open(p, "w"), indent=1)
EOF

python3 -I - "$out/fetches.jsonl" <<'EOF'
import json, sys, collections
r = [json.loads(l) for l in open(sys.argv[1])]
s = collections.defaultdict(lambda: {"ok": 0, "failed": 0, "errors": []})
for x in r:
    k = f'{x["stream"]} {x["proto"]}'
    good = x["curl_exit"] == 0 and x["status"] == "206" and x["bytes"] == "1048576"
    s[k]["ok" if good else "failed"] += 1
    if not good:
        s[k]["errors"].append(f'{x["offset_pct"]}%: exit {x["curl_exit"]} status {x["status"]} {x["bytes"]} B {x["error"][:80]}')
print("===RESULT=== " + json.dumps(s))
EOF
