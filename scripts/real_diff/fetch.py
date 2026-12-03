"""Snapshot real pages into vnu_diff.pages: homepage + 2 same-origin links per Tranco domain.

Usage: fetch.py [--domains 200] [--top 1500]
Sites already in the DB count toward --domains, so a pilot of 10 then 200 fetches 190 more.
"""
import argparse
import concurrent.futures
import csv
import hashlib
import io
import os
import pathlib
import re
import urllib.error
import urllib.parse
import urllib.request
import zipfile
import zlib
from html.parser import HTMLParser

import db

TRANCO_URL = "https://tranco-list.eu/top-1m.csv.zip"
CACHE = pathlib.Path(os.environ.get("REAL_DIFF_CACHE", pathlib.Path.home() / ".cache" / "vnu-real-diff"))
UA = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
TIMEOUT = 15
MAX_BYTES = 5 * 1024 * 1024
LINKS_PER_SITE = 2

# Infrastructure, CDN, API and tracking hosts: no human-facing homepage.
SKIP_DOMAIN = re.compile(
    r"(^|[.-])(cdn|api|apis|static|img|images|assets|edge|dns|ntp|ocsp|crl|pki|telemetry|metrics|analytics|ads?|adserver|tracking|pixel)[.-]"
    r"|akamai|cloudfront|cloudflare|fastly|edgekey|edgesuite|azureedge|azurefd|amazonaws|googleapis|gstatic|googleusercontent|"
    r"doubleclick|googlesyndication|googletagmanager|google-analytics|fbcdn|fbsbx|cdninstagram|twimg|ytimg|ggpht|"
    r"akadns|akamaized|apple-dns|icloud-content|aaplimg|mzstatic|windowsupdate|msftncsi|msedge|trafficmanager|"
    r"root-servers|gtld-servers|nic\.|digicert|letsencrypt|sentry|newrelic|nr-data|hotjar|onetrust|cookielaw|"
    r"\.arpa$|\.local$"
)
SKIP_ADULT = re.compile(
    r"porn|xxx|sex|xvideos|xhamster|xnxx|redtube|youporn|tube8|spankbang|onlyfans|chaturbate|stripchat|"
    r"bongacams|livejasmin|cam4|camsoda|myfreecams|brazzers|hentai|nhentai|rule34|eporner|motherless|fapello|erome"
)
LOGIN_PATH = re.compile(r"/(login|signin|sign-in|sign_in|auth|oauth|sso|account/login|accounts)(/|\?|$)", re.I)
NON_HTML_EXT = re.compile(
    r"\.(pdf|jpe?g|png|gif|webp|svg|ico|zip|gz|rar|7z|exe|dmg|apk|mp[34]|mov|avi|webm|css|js|json|xml|rss|txt|docx?|xlsx?|pptx?)$",
    re.I,
)


def tranco_domains(top):
    CACHE.mkdir(parents=True, exist_ok=True)
    zpath = CACHE / "top-1m.csv.zip"
    if not zpath.exists():
        print(f"downloading {TRANCO_URL}")
        req = urllib.request.Request(TRANCO_URL, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=120) as resp:
            zpath.write_bytes(resp.read())
    with zipfile.ZipFile(zpath) as zf:
        name = zf.namelist()[0]
        with zf.open(name) as fh:
            rows = csv.reader(io.TextIOWrapper(fh, encoding="utf-8"))
            out = []
            for rank, domain in rows:
                out.append((int(rank), domain.strip().lower()))
                if len(out) >= top:
                    break
    return out


def decode(body, content_type):
    m = re.search(r"charset=([\w.:-]+)", content_type or "", re.I)
    charset = m.group(1) if m else None
    if not charset:
        m = re.search(rb"<meta[^>]+charset=[\"']?([\w.:-]+)", body[:4096], re.I)
        charset = m.group(1).decode("ascii", "replace") if m else "utf-8"
    try:
        text = body.decode(charset, errors="replace")
    except LookupError:
        text = body.decode("utf-8", errors="replace")
    return text.replace("\x00", "")


def get_html(url):
    """Return (final_url, status, content_type, html) for a 200 text/html page, else raise."""
    req = urllib.request.Request(
        url,
        headers={"User-Agent": UA, "Accept": "text/html,application/xhtml+xml;q=0.9,*/*;q=0.8"},
    )
    with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
        ctype = resp.headers.get("Content-Type", "")
        if resp.status != 200:
            raise ValueError(f"status {resp.status}")
        if "text/html" not in ctype.lower():
            raise ValueError(f"not html: {ctype}")
        body = resp.read(MAX_BYTES + 1)
        if len(body) > MAX_BYTES:
            raise ValueError("over 5MB")
        # Some servers compress even without Accept-Encoding.
        encoding = resp.headers.get("Content-Encoding", "identity").lower()
        if encoding in ("gzip", "x-gzip", "deflate"):
            inflater = zlib.decompressobj(47 if "gzip" in encoding else 15)
            body = inflater.decompress(body, MAX_BYTES + 1)
            if len(body) > MAX_BYTES or inflater.unconsumed_tail:
                raise ValueError("over 5MB after decompression")
        elif encoding != "identity":
            raise ValueError(f"unsupported Content-Encoding: {encoding}")
        final = resp.geturl()
    if LOGIN_PATH.search(urllib.parse.urlsplit(final).path):
        raise ValueError(f"redirect to login: {final}")
    return final, resp.status, ctype, decode(body, ctype)


class LinkParser(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.hrefs = []

    def handle_starttag(self, tag, attrs):
        if tag == "a":
            href = dict(attrs).get("href")
            if href:
                self.hrefs.append(href)


def internal_links(base, html):
    parser = LinkParser()
    parser.feed(html)
    origin = urllib.parse.urlsplit(base)
    seen, out = {base.split("#")[0].rstrip("/")}, []
    for href in parser.hrefs:
        url = urllib.parse.urljoin(base, href.strip()).split("#")[0]
        parts = urllib.parse.urlsplit(url)
        if parts.scheme not in ("http", "https") or parts.netloc != origin.netloc:
            continue
        if NON_HTML_EXT.search(parts.path) or LOGIN_PATH.search(parts.path):
            continue
        key = url.rstrip("/")
        if key in seen or parts.path in ("", "/"):
            continue
        seen.add(key)
        out.append(url)
    return out


def fetch_site(rank, domain):
    """Homepage + LINKS_PER_SITE internal pages, or None when the homepage is unusable."""
    home = err = None
    for url in (f"https://{domain}/", f"https://www.{domain}/"):
        try:
            home = get_html(url)
            break
        except Exception as e:
            err = str(e)[:120]
    if home is None:
        return domain, rank, None, err
    pages = [home]
    for link in internal_links(home[0], home[3])[:8]:
        if len(pages) > LINKS_PER_SITE:
            break
        try:
            page = get_html(link)
        except Exception:
            continue
        if all(page[0] != p[0] for p in pages):
            pages.append(page)
    return domain, rank, pages, None


def save(conn, domain, rank, pages):
    conn.execute("INSERT INTO vnu_diff.sites (domain, rank) VALUES (%s, %s) ON CONFLICT DO NOTHING", (domain, rank))
    for url, status, ctype, html in pages:
        conn.execute(
            "INSERT INTO vnu_diff.pages (site, url, http_status, content_type, html, sha256)"
            " VALUES (%s, %s, %s, %s, %s, %s) ON CONFLICT (url) DO NOTHING",
            (domain, url, status, ctype, html, hashlib.sha256(html.encode("utf-8")).hexdigest()),
        )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--domains", type=int, default=200, help="total sites wanted in the DB")
    ap.add_argument("--top", type=int, default=1500, help="Tranco ranks to consider")
    ap.add_argument("--workers", type=int, default=8)
    args = ap.parse_args()

    conn = db.connect()
    have = {r[0] for r in conn.execute("SELECT domain FROM vnu_diff.sites")}
    need = args.domains - len(have)
    if need <= 0:
        print(f"already {len(have)} sites, nothing to fetch")
        return
    candidates = [
        (rank, d) for rank, d in tranco_domains(args.top)
        if d not in have and not SKIP_DOMAIN.search(d) and not SKIP_ADULT.search(d)
    ]
    print(f"{len(candidates)} candidate domains, need {need}")

    added = failed = 0
    pool = concurrent.futures.ThreadPoolExecutor(max_workers=args.workers)
    futures = [pool.submit(fetch_site, rank, d) for rank, d in candidates]
    try:
        for fut in concurrent.futures.as_completed(futures):
            domain, rank, pages, err = fut.result()
            if pages is None:
                failed += 1
                continue
            save(conn, domain, rank, pages)
            added += 1
            print(f"[{added}/{need}] #{rank} {domain}: {len(pages)} pages")
            if added >= need:
                break
    finally:
        pool.shutdown(wait=True, cancel_futures=True)
    total = conn.execute("SELECT count(*) FROM vnu_diff.pages").fetchone()[0]
    print(f"added {added} sites, {failed} homepages skipped; {total} pages in DB")


if __name__ == "__main__":
    main()
