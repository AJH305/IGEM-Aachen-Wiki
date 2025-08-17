import os
import functools
from http.server import SimpleHTTPRequestHandler, HTTPServer

class SPARequestHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args, base_url="/aachen", directory='dist', **kwargs):
        self.base_url = base_url.rstrip("/")
        super().__init__(*args, directory=directory, **kwargs)

    def do_GET(self):
        # Entferne den Base-URL-Prefix
        if self.path.startswith(self.base_url):
            self.path = self.path[len(self.base_url):] or "/"

        # Wenn das Ziel existiert, liefere es aus
        full_path = os.path.join(self.directory, self.path.lstrip("/"))
        if os.path.isfile(full_path):
            return super().do_GET()

        # Sonst: SPA-Fallback → index.html
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.end_headers()
        with open(os.path.join(self.directory, "index.html"), "rb") as f:
            self.wfile.write(f.read())

def run(server_class=HTTPServer, port=8000):
    handler = functools.partial(SPARequestHandler, base_url="/aachen", directory='dist')
    httpd = server_class(('', port), handler)
    print(f"Serving at http://127.0.0.1:{port}{handler.keywords['base_url']}")
    httpd.serve_forever()

if __name__ == '__main__':
    run()
