"""Serve only static browser content. Use a trusted certificate outside loopback."""
import os
import ssl
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

host = os.getenv("HOST", "127.0.0.1")
port = int(os.getenv("PORT", "8043"))
local = host in ("localhost", "127.0.0.1")
root = "dist" if not local or os.getenv("RELEASE") else "web"
server = ThreadingHTTPServer((host, port), partial(SimpleHTTPRequestHandler, directory=root))
tls = os.getenv("CERT")
if tls:
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(tls, os.environ["KEY"])
    server.socket = context.wrap_socket(server.socket, server_side=True)
elif not local:
    raise SystemExit("Set CERT and KEY for LAN HTTPS")
print(f"{'https' if tls else 'http'}://{host}:{port}/ ({root})", flush=True)
server.serve_forever()
