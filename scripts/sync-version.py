#!/usr/bin/env python3
"""Sync version stamps from the single source of truth (Cargo.toml, or `version_from`
in .version-sync.json) into the published page, app.json, CITATION.cff and any
configured text patterns. It also keeps the SHA-256 hashes in the Content-Security-Policy
`script-src` of every published page (docs/index.html and docs/turbocursa.html) equal to its
inline scripts: the version patterns below rewrite text inside an inline <script> of the
landing page (the I18N dictionary), and scripts/embed-wasm.py swaps the base64 WebAssembly
module inside the inline game script of the game page; a stale hash makes the browser block
that script (the game would not start). Finally it writes into docs/sw.js the build key (the ".u<8 hex>" suffix of the cache name =
SHA-256 of the published pages), so that ANY republication changes sw.js and the open pages offer "Update". Standard library only.

  python3 -I scripts/sync-version.py            # rewrite what is out of date
  python3 -I scripts/sync-version.py --check    # exit 1 if anything is out of date (no writes)
  python3 -I scripts/sync-version.py --check-csp  # only the script-src hashes and the sw.js build key (what ./check.sh runs): exit 1 if stale
  python3 -I scripts/sync-version.py --stamp dist/sw.js dist/turbocursa.html   # build key of a built page into its worker (build_web.sh)

The release asset (dist/turbocursa.html, made by ./build_web.sh) is the template web/index.template.html with the
WebAssembly module inlined, so the SHA-256 of its inline script exists only once the page is final:

  python3 -I scripts/sync-version.py --page dist/turbocursa.html            # write the hashes into that page's CSP (build_web.sh)
  python3 -I scripts/sync-version.py --page dist/turbocursa.html --check    # no write: exit 1 unless the policy is strict and current
  python3 -I scripts/sync-version.py --check-template   # the template + a stand-in module through that same step (what ./check.sh runs)
"""
import base64, datetime, glob, hashlib, json, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CFG = json.loads((ROOT / ".version-sync.json").read_text(encoding="utf-8"))
CHECK = "--check" in sys.argv
TODAY = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")
pending = {}  # path -> new text
notes = []


def read(p):
    return pending.get(p) if p in pending else p.read_text(encoding="utf-8")


def put(p, text, why):
    if text != read(p):
        pending[p] = text
        notes.append(f"{p.relative_to(ROOT)}: {why}")


SCRIPT_RE = re.compile(r"<script\b([^>]*)>([\s\S]*?)</script>", re.I)
CSP_RE = re.compile(r"<meta[^>]+http-equiv=[\"']Content-Security-Policy[\"'][^>]*>", re.I)
# types that run (or, for the sandbox type, are copied into sandboxed iframes) and so need a hash
HASHED_TYPES = {"", "text/javascript", "application/javascript", "module", "text/x-fff-sandbox"}
# the build key at the end of the cache name in sw.js
SW_KEY_RE = re.compile(r'^(const CACHE = "[^"]*?)\.u[0-9a-f]*(";)', re.M)


def stamp_key(sw_text, page_texts):
    """`sw_text` with ".u<8 hex of SHA-256 of the pages>" at the end of its cache name."""
    if not SW_KEY_RE.search(sw_text):
        sys.exit('sync-version: sw.js has no `const CACHE = "….u…";` line')
    key = hashlib.sha256("\0".join(page_texts).encode("utf-8")).hexdigest()[:8]
    return SW_KEY_RE.sub(lambda m: m.group(1) + ".u" + key + m.group(2), sw_text, count=1)


def script_hashes(html):
    """'sha256-...' sources for every inline script that needs one, in document order, without repeats."""
    out = []
    for m in SCRIPT_RE.finditer(html):
        attrs, body = m.group(1), m.group(2)
        if re.search(r"\bsrc\s*=", attrs, re.I) or not body.strip():
            continue
        t = (re.search(r"\btype\s*=\s*[\"']?([^\"'\s>]*)", attrs, re.I) or (None, ""))[1].lower()
        if t not in HASHED_TYPES:
            continue
        h = "'sha256-" + base64.b64encode(hashlib.sha256(body.encode("utf-8")).digest()).decode("ascii") + "'"
        if h not in out:
            out.append(h)
    return out


def outside_scripts(html):
    """`html` with the text of every <script> element blanked out (same length, so offsets still match):
    markup searches then cannot hit a string that merely sits inside a script."""
    return SCRIPT_RE.sub(lambda m: m.group(0)[:m.start(2) - m.start(0)] + " " * len(m.group(2)) + m.group(0)[m.end(2) - m.start(0):], html)


def refresh_csp_hashes(html):
    """Rewrite the hash list of the first CSP meta's script-src (pages without script-src, or with 'unsafe-inline', are left alone)."""
    mm = CSP_RE.search(outside_scripts(html))
    meta = mm and html[mm.start():mm.end()]
    cm = meta and re.search(r"content=(\"([^\"]*)\"|'([^']*)')", meta, re.I)
    if not cm:
        return html
    content = cm.group(2) if cm.group(2) is not None else cm.group(3)
    sm = re.search(r"(^|;\s*)script-src([^;]*)", content)
    if not sm or "'unsafe-inline'" in sm.group(2):
        return html
    kept = re.sub(r"\s*'sha256-[^']+'", "", sm.group(2)).strip()
    hashes = script_hashes(html)
    new_dir = "script-src" + (" " + kept if kept else "") + ("".join(" " + h for h in hashes))
    new_content = content[:sm.start()] + sm.group(1) + new_dir + content[sm.end():]
    if new_content == content:
        return html
    q = cm.group(1)[0]
    return html[:mm.start()] + meta.replace(cm.group(0), "content=" + q + new_content + q) + html[mm.end():]


def csp_protected(html):
    """True when the page has a CSP script-src that refresh_csp_hashes maintains (no 'unsafe-inline')."""
    mm = CSP_RE.search(outside_scripts(html))
    sm = mm and re.search(r"(^|[\"';\s])script-src([^;\"]*)", mm.group(0))
    return bool(sm) and "'unsafe-inline'" not in sm.group(2)


def check_csp_only():
    """--check-csp: only the script-src hashes of the published pages, for ./check.sh and CI (a pull request that edits an
    inline script without refreshing its hash would ship a page the browser refuses to run). Returns the exit code."""
    stale, ok = [], []
    for rel in CFG.get("html", ["index.html"]):
        p = ROOT / CFG.get("pages", ".") / rel
        s = p.read_text(encoding="utf-8")
        name = str(p.relative_to(ROOT))
        if not csp_protected(s):
            print(f"warning: {name} has no hash-based script-src (missing, or it allows 'unsafe-inline')", file=sys.stderr)
        elif refresh_csp_hashes(s) != s:
            stale.append(name)
        else:
            ok.append(name)
    pages = ROOT / CFG.get("pages", ".")
    sw = (pages / "sw.js").read_text(encoding="utf-8")
    old_key = stamp_key(sw, [(pages / rel).read_text(encoding="utf-8") for rel in CFG.get("html", ["index.html"])]) != sw
    if stale:
        print("CSP script-src hashes do not match the inline scripts of: " + ", ".join(stale))
    if old_key:
        print("the build key of sw.js does not match the published pages (open pages would not offer the update)")
    if stale or old_key:
        print("  fix: python3 -I scripts/sync-version.py")
        return 1
    print("CSP script-src hashes match the inline scripts of: " + (", ".join(ok) or "(no page has a hash-based script-src)"))
    print("sw.js build key matches the published pages")
    return 0


def page_problems(html):
    """Why the CSP of a BUILT page (the release asset) is not a strict, current one; [] when it is. Stricter than the
    published pages above, which only warn: for a built page a policy that still allows 'unsafe-inline' is the very thing to catch."""
    if not CSP_RE.search(outside_scripts(html)):
        return ["no Content-Security-Policy <meta>"]
    if not csp_protected(html):
        return ["script-src is missing or allows 'unsafe-inline' (the template must carry neither: this step only adds hashes)"]
    if not script_hashes(html):
        return ["no inline script found, so nothing to hash (wrong file?)"]
    if refresh_csp_hashes(html) != html:
        return ["the script-src hashes are not the SHA-256 of the page's inline scripts (run without --check to rewrite them)"]
    return []


def page_mode(arg):
    """--page FILE: write (or with --check only verify) the script-src hashes of a built page. Returns the exit code."""
    p = pathlib.Path(arg)
    s = p.read_text(encoding="utf-8")
    did = "current"
    if not CHECK:
        if not csp_protected(s):
            print(f"{p}: script-src is missing or allows 'unsafe-inline': fix the template, the hashes would not make it strict", file=sys.stderr)
            return 1
        t = refresh_csp_hashes(s)
        if t != s:
            p.write_text(t, encoding="utf-8")
            did = "written"
        s = t
    bad = page_problems(s)
    if bad:
        print(f"{p}: CSP is not strict and current:\n  " + "\n  ".join(bad), file=sys.stderr)
        return 1
    print(f"{p}: CSP script-src = {len(script_hashes(s))} SHA-256 hash(es) of the inline script(s), no 'unsafe-inline' ({did})")
    return 0


def check_template():
    """--check-template: put a stand-in WebAssembly module into the template and run it through the build's hash step, so a template
    edit that would break the release build (its policy allows 'unsafe-inline' again, its CSP meta is gone) fails ./check.sh instead of
    the tag. The real module only changes the text of the script, never whether the step works."""
    rel = CFG.get("template")
    if not rel:
        print("no `template` in .version-sync.json: nothing to check")
        return 0
    s = (ROOT / rel).read_text(encoding="utf-8").replace("__WASM_B64__", "AGFzbQEAAAA" + "A" * 1200).replace("__VERSION__", "0.0.0")
    if not csp_protected(s):
        print(f"{rel}: script-src is missing or allows 'unsafe-inline': the build only adds hashes, so the release asset would not be strict", file=sys.stderr)
        return 1
    bad = page_problems(refresh_csp_hashes(s))
    if bad:
        print(f"{rel}: the hash step does not give a strict, current policy:\n  " + "\n  ".join(bad), file=sys.stderr)
        return 1
    print(f"{rel}: with a module inlined, the hash step gives a strict script-src ({len(script_hashes(s))} hash(es), no 'unsafe-inline')")
    return 0


def source_version():
    vf = CFG.get("version_from")
    if vf:
        text, rx = (ROOT / vf["file"]).read_text(encoding="utf-8"), vf["regex"]
    else:
        text, rx = (ROOT / "Cargo.toml").read_text(encoding="utf-8"), r'^version\s*=\s*"([^"]+)"'
    m = re.search(rx, text, re.M)
    if not m:
        sys.exit("sync-version: cannot read the source version")
    return m.group(1)


def sub_group(text, rx, value, flags=re.M):
    """Replace capture group 1 of every match of rx with value."""
    out, last = [], 0
    for m in re.finditer(rx, text, flags):
        out.append(text[last:m.start(1)] + value)
        last = m.end(1)
    out.append(text[last:])
    return "".join(out)


if "--check-csp" in sys.argv:
    sys.exit(check_csp_only())
if "--check-template" in sys.argv:
    sys.exit(check_template())
if "--stamp" in sys.argv:
    args = sys.argv[sys.argv.index("--stamp") + 1:]
    if len(args) < 2:
        sys.exit("sync-version: --stamp needs a sw.js and its page(s)")
    w = pathlib.Path(args[0])
    w.write_text(stamp_key(w.read_text(encoding="utf-8"), [pathlib.Path(a).read_text(encoding="utf-8") for a in args[1:]]), encoding="utf-8")
    print(f"{w}: build key written")
    sys.exit(0)
if "--page" in sys.argv:
    i = sys.argv.index("--page")
    if i + 1 >= len(sys.argv):
        sys.exit("sync-version: --page needs a file")
    sys.exit(page_mode(sys.argv[i + 1]))

new = source_version()
pages = ROOT / CFG.get("pages", ".")
appjson = pages / "app.json"
old = None
if appjson.exists():
    old = json.loads(appjson.read_text(encoding="utf-8")).get("version")
changed_version = old != new

# 1. <meta name="application-version"> / last-updated in the published pages
for rel in CFG.get("html", ["index.html"]):
    p = pages / rel
    s = read(p)
    m = re.search(r'<meta name="application-version" content="([^"]*)">', s)
    if m and m.group(1) == new:
        continue
    if m:
        s = s.replace(m.group(0), f'<meta name="application-version" content="{new}">')
        s = re.sub(r'(<meta name="last-updated" content=")[^"]*(">)', r"\g<1>" + TODAY + r"\g<2>", s, count=1)
    else:
        tags = f'<meta name="application-version" content="{new}">\n<meta name="last-updated" content="{TODAY}">\n'
        e = re.search(r"<!--fff:kit:end[^>]*-->\n?", s) or re.search(r"<meta charset[^>]*>\n?", s)
        if not e:
            sys.exit(f"sync-version: no place for the meta tags in {p}")
        pos = e.end()
        s = s[:pos] + ("" if s[pos - 1] == "\n" else "\n") + tags + s[pos:]
    put(p, s, f"application-version {new}")

# 2. app.json
slug = CFG.get("slug") or ROOT.name.lower()
data = {}
if appjson.exists():
    data = json.loads(appjson.read_text(encoding="utf-8"))
if data.get("version") != new:
    data.update({"name": data.get("name") or CFG.get("name") or ROOT.name, "slug": slug,
                 "version": new, "updated": TODAY,
                 "repository": data.get("repository") or CFG.get("repository"),
                 "url": data.get("url") or f"https://{slug}.chiuta.ro/"})
    pending[appjson] = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    notes.append(f"{appjson.relative_to(ROOT)}: version {new}")

# 3. CITATION.cff
cff = ROOT / "CITATION.cff"
if cff.exists():
    s = sub_group(read(cff), r'^version:\s*"?([^"\n]+)"?', new)
    if s != read(cff):
        s = sub_group(s, r"^date-released:\s*(\S+)", TODAY)
    put(cff, s, f"version {new}")

# 4. configured text patterns (capture group 1 = the version)
for item in CFG.get("patterns", []):
    for f in sorted(glob.glob(str(ROOT / item["file"]))):
        p = pathlib.Path(f)
        put(p, sub_group(read(p), item["regex"], new), f"text version {new}")
# dates next to a version are refreshed only when the version actually changed
if changed_version:
    for item in CFG.get("date_patterns", []):
        for f in sorted(glob.glob(str(ROOT / item["file"]))):
            p = pathlib.Path(f)
            put(p, sub_group(read(p), item["regex"], TODAY), f"date {TODAY}")

# 5. CSP script-src hashes follow the inline scripts of the published pages (step 4 edits text inside a <script>)
for rel in CFG.get("html", ["index.html"]):
    p = pages / rel
    put(p, refresh_csp_hashes(read(p)), "CSP script-src hashes")

# 6. the build key in the cache name of the published service worker follows the final text of the pages
worker = pages / "sw.js"
if worker.exists():
    put(worker, stamp_key(read(worker), [read(pages / rel) for rel in CFG.get("html", ["index.html"])]), "build key")

if CHECK:
    if notes:
        print("version stamps out of date (source version %s):" % new)
        print("\n".join("  " + n for n in notes))
        sys.exit(1)
    print("version stamps in sync:", new)
else:
    for p, t in pending.items():
        p.write_text(t, encoding="utf-8")
    print(("updated to " + new + ":\n  " + "\n  ".join(notes)) if notes else "already in sync: " + new)
