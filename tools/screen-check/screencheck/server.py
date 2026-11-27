"""A small local web server for page files, so they load over http like the real app."""

import http.server
import re
import socketserver
import threading
import urllib.parse

DOCTYPE = re.compile(r"\s*<!doctype", re.IGNORECASE)
PATH_PARTS = 2  # "<page key>/<file>"
WRAP_START = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8">'
    '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
)


def is_fragment(text):
    """True for a page with no doctype (a fragment a host page would complete)."""
    return not DOCTYPE.match(text)


class Server:
    """Serves page files over http, wrapping fragments that have no doctype.

    Served as is, a fragment would render in quirks mode, so the tool adds the
    missing start. Other files in the page's folder are served as they are.
    """

    def __init__(self):
        self.wrapped = {}
        self.roots = {}
        self.httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), self._handler())
        self.port = self.httpd.server_address[1]
        threading.Thread(target=self.httpd.serve_forever, daemon=True).start()

    def _handler(self):
        outer = self

        class Handler(http.server.SimpleHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                path = urllib.parse.urlparse(self.path).path
                if path == "/favicon.ico":
                    self.send_response(204)
                    self.end_headers()
                elif path in outer.wrapped:
                    body = outer.wrapped[path]
                    self.send_response(200)
                    self.send_header("Content-Type", "text/html; charset=utf-8")
                    self.send_header("Content-Length", str(len(body)))
                    self.end_headers()
                    self.wfile.write(body)
                else:
                    super().do_GET()

            def translate_path(self, path):
                parts = urllib.parse.unquote(urllib.parse.urlparse(path).path).lstrip("/").split("/", 1)
                root = outer.roots.get(parts[0])
                if root is None or len(parts) < PATH_PARTS:
                    return "/nonexistent"
                target = (root / parts[1]).resolve()
                return str(target) if root in target.parents or target == root else "/nonexistent"

        return Handler

    def add(self, file):
        """Serves a page file; returns its URL."""
        key = f"p{len(self.roots)}"
        self.roots[key] = file.parent
        text = file.read_text(encoding="utf-8")
        url_path = f"/{key}/{urllib.parse.quote(file.name)}"
        if is_fragment(text):
            self.wrapped[url_path] = (WRAP_START + text).encode("utf-8")
        return f"http://127.0.0.1:{self.port}{url_path}"

    def close(self):
        self.httpd.shutdown()
