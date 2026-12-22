# /// script
# requires-python = ">=3.11"
# dependencies = ["playwright==1.65.2", "axe-playwright-python==0.1.4"]
# ///
"""Every page a daemon serves, and the portal on its fixtures, in light, dark
and more contrast: axe finds no violation, no request is refused, and a
gallery of what was checked is written.

    cargo build -p hemsd -p bemsd -p cemsd
    npm ci --prefix web/portal            # for the portal; skipped without it
    uv run xtask/design_check.py target/debug [target/gallery]

Open target/gallery/index.html to review a change before it is merged.
"""

import html
import os
import socket
import subprocess
import sys
import time
import urllib.request
from contextlib import ExitStack, contextmanager
from pathlib import Path

from axe_playwright_python.sync_playwright import Axe
from playwright.sync_api import sync_playwright

SCHEMES = [
    ("light", {"color_scheme": "light"}),
    ("dark", {"color_scheme": "dark"}),
    ("more-contrast", {"color_scheme": "light", "contrast": "more"}),
]


@contextmanager
def daemon(binary, *args, ready=None, timeout=240):
    """Start a daemon's demo on a free loopback port; yield its base URL and login."""
    process = subprocess.Popen(
        [binary, *args, "--listen", "127.0.0.1:0"], stderr=subprocess.PIPE, text=True
    )
    try:
        line, login = "", None
        while "Open http://" not in line:
            line = process.stderr.readline()
            if line.startswith("Local demo login: "):
                user, password = line.removeprefix("Local demo login: ").strip().split(" / ")
                login = {"username": user, "password": password}
            if not line and process.poll() is not None:
                raise RuntimeError(f"{binary} {' '.join(args)} exited before it listened")
        base = line.split("Open ", 1)[1].split()[0].rstrip("/")
        if ready:
            deadline = time.monotonic() + timeout
            while time.monotonic() < deadline:
                try:
                    with urllib.request.urlopen(base + ready, timeout=2) as r:
                        if r.status == 200:
                            break
                except OSError:
                    time.sleep(0.5)
        yield base, login
    finally:
        process.terminate()
        process.wait(timeout=10)


@contextmanager
def portal(root=Path(__file__).resolve().parents[1] / "web/portal", timeout=60):
    """The household portal on its fixtures, served by Vite on a free loopback port."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    vite = root / "node_modules/.bin/vite"
    process = subprocess.Popen(
        [str(vite), "--mode", "fixtures", "--host", "127.0.0.1", "--port", str(port), "--strictPort"],
        cwd=root, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    base = f"http://127.0.0.1:{port}"
    try:
        deadline = time.monotonic() + timeout
        while True:
            try:
                with urllib.request.urlopen(base + "/", timeout=2):
                    break
            except OSError:
                if time.monotonic() > deadline or process.poll() is not None:
                    raise RuntimeError("the portal's Vite server did not start") from None
                time.sleep(0.3)
        yield base, None
    finally:
        process.terminate()
        process.wait(timeout=10)


def pages(bins):
    """(name, base-starter, paths) for every page the daemons serve."""
    return [
        ("hemsd", (bins / "hemsd", "demo", "--days", "1"), "/v1/home",
         ["/?capture#now", "/?capture#plan", "/?capture#day", "/?capture#setup", "/?capture#glance"]),
        ("bemsd", (bins / "bemsd", "demo"), None, ["/", "/comfort"]),
        ("bemsd community", (bins / "bemsd", "community"), None, ["/"]),
        ("cemsd", (bins / "cemsd", "demo"), None, ["/"]),
        ("portal", None, None, ["/"]),
    ]


def main(bins: Path, gallery: Path) -> int:
    gallery.mkdir(parents=True, exist_ok=True)
    problems, shots = [], []
    axe = Axe()
    mac = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    chrome = os.getenv("CHROME") or (str(mac) if mac.exists() else None)
    with sync_playwright() as pw, ExitStack() as stack:
        browser = pw.chromium.launch(executable_path=chrome)
        for name, command, ready, paths in pages(bins):
            if command is None:
                if not (Path(__file__).resolve().parents[1] / "web/portal/node_modules").exists():
                    print(f"{name}: skipped, run npm ci --prefix web/portal", file=sys.stderr)
                    continue
                base, login = stack.enter_context(portal())
            else:
                binary, *args = command
                base, login = stack.enter_context(daemon(str(binary), *args, ready=ready))
            for path in paths:
                for scheme, media in SCHEMES:
                    context = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, http_credentials=login)
                    page = context.new_page()
                    page.emulate_media(color_scheme=media["color_scheme"], contrast=media.get("contrast"))
                    refused = []
                    page.on("requestfailed", lambda r, refused=refused: refused.append(f"{r.url}: {r.failure}"))
                    page.on("response", lambda r, refused=refused: r.status >= 400 and refused.append(f"{r.status} {r.url}"))
                    page.on("console", lambda m, refused=refused: m.type == "error" and "status of" not in m.text and refused.append(m.text))
                    page.goto(base + path, wait_until="networkidle")
                    page.wait_for_timeout(400)
                    where = f"{name} {path} ({scheme})"
                    problems += [f"{where}: refused {r}" for r in refused]
                    result = axe.run(page)
                    for v in result.response["violations"]:
                        targets = ", ".join(t for n in v["nodes"][:3] for t in n["target"])
                        problems.append(f"{where}: {v['id']} ({v['impact']}) {v['help']} at {targets}")
                    file = f"{name}-{path.strip('/?#').replace('/', '_').replace('#', '-') or 'index'}-{scheme}.png".replace(" ", "-")
                    page.screenshot(path=gallery / file, full_page=True)
                    shots.append((where, file))
                    context.close()
        browser.close()
    cells = "\n".join(
        f'<figure><img src="{html.escape(f)}" alt="" loading="lazy"><figcaption>{html.escape(w)}</figcaption></figure>'
        for w, f in shots
    )
    (gallery / "index.html").write_text(
        '<!doctype html><meta charset="utf-8"><title>ems gallery</title>'
        "<style>body{font:13px system-ui;margin:24px}main{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:16px}"
        "img{width:100%;border:1px solid #ccc}figure{margin:0}</style>"
        f"<h1>Every served page, light, dark and more contrast</h1><main>{cells}</main>"
    )
    for p in problems:
        print(p, file=sys.stderr)
    print(f"{len(shots)} page states checked; gallery: {gallery / 'index.html'}")
    return 1 if problems else 0


if __name__ == "__main__":
    bins = Path(sys.argv[1] if len(sys.argv) > 1 else "target/debug")
    gallery = Path(sys.argv[2] if len(sys.argv) > 2 else "target/gallery")
    sys.exit(main(bins, gallery))
