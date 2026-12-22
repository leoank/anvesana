"""Compare a restored tree with the live files it came from.

usage: compare.py <restore dir> <backup start, epoch s> <path>...
Every live regular file is hashed against its restored copy. Files modified after the backup
started are listed apart: they may differ rightly. Missing files are grouped by the directory
that explains them, to be read against the exclude list. Prints counts and names, never contents.
"""
import collections, concurrent.futures as cf, hashlib, json, os, sys

root, start, paths = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
sha = lambda p: hashlib.file_digest(open(p, "rb"), "sha256").hexdigest()

def walk(top):
    for d, dirs, files in os.walk(top):
        for f in files:
            p = os.path.join(d, f)
            if os.path.isfile(p) and not os.path.islink(p):
                yield p

def one(p):
    r = root + p
    try:
        if not os.path.exists(r):
            return "missing", p
        same = os.path.getsize(p) == os.path.getsize(r) and sha(p) == sha(r)
        return ("same" if same else "changed_since" if os.path.getmtime(p) >= start - 1 else "DIFFERENT"), p
    except FileNotFoundError:
        return "gone_since", p

res = collections.defaultdict(list)
with cf.ThreadPoolExecutor(4) as ex:
    for k, p in ex.map(one, (p for top in paths for p in walk(top))):
        res[k].append(p)
MARK = {"target", "node_modules", ".venv", ".direnv", "__pycache__", "nixpkgs", "cache", "debug", "plugins", "telemetry"}
def why(p):
    parts = p.split("/")
    i = next((i for i, x in enumerate(parts) if x in MARK), None)
    return "/".join(parts[: i + 1]) if i else p
print("===RESULT=== " + json.dumps({
    **{k: len(res[k]) for k in ("same", "DIFFERENT", "changed_since", "gone_since", "missing")},
    "different_files": res["DIFFERENT"][:20], "changed_files": res["changed_since"][:20],
    "missing_by_reason": collections.Counter(map(why, res["missing"])).most_common(25)}))
sys.exit(1 if res["DIFFERENT"] or not res["same"] else 0)
