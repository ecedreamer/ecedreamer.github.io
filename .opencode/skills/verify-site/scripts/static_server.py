#!/usr/bin/env python3
"""Serve a built Dioxus output folder the way GitHub Pages does.

Usage:
    python3 static_server.py <output-dir> [port]     # default port 8080

- /path and /path/ serve path/index.html with HTTP 200 when it exists
- unknown paths serve 404.html with HTTP 404
- serves .wasm with application/wasm and disables caching for local testing
"""

import http.server
import mimetypes
import os
import sys
import urllib.parse

if len(sys.argv) < 2:
    sys.exit("usage: static_server.py <output-dir> [port]")

ROOT = os.path.abspath(sys.argv[1])
PORT = int(sys.argv[2]) if len(sys.argv) > 2 else 8080


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass

    def send_file(self, fs_path, status=200):
        try:
            with open(fs_path, "rb") as handle:
                body = handle.read()
        except OSError:
            self.send_error(500)
            return
        ctype = mimetypes.guess_type(fs_path)[0] or "application/octet-stream"
        if fs_path.endswith(".wasm"):
            ctype = "application/wasm"
        if ctype.startswith("text/") or ctype in ("application/javascript", "application/json"):
            ctype += "; charset=utf-8"
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def handle_req(self):
        path = urllib.parse.unquote(urllib.parse.urlsplit(self.path).path)
        # Keep requests inside ROOT.
        rel = os.path.normpath("/" + path.lstrip("/")).lstrip("/")
        fs_path = os.path.join(ROOT, rel)
        if os.path.commonpath([ROOT, os.path.abspath(fs_path)]) != ROOT:
            self.send_error(403)
            return
        if os.path.isdir(fs_path):
            fs_path = os.path.join(fs_path, "index.html")
        if os.path.isfile(fs_path):
            self.send_file(fs_path, 200)
        else:
            not_found = os.path.join(ROOT, "404.html")
            if os.path.isfile(not_found):
                self.send_file(not_found, 404)
            else:
                self.send_error(404)

    def do_GET(self):
        self.handle_req()

    def do_HEAD(self):
        self.handle_req()


if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    print(f"serving {ROOT} on http://localhost:{PORT}/", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
