#!/usr/bin/env python3
"""Exercise the NBD actuator's HTTPS client against two loopback controllers."""

import base64
import json
import os
from pathlib import Path
import ssl
import subprocess
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = Path(__file__).resolve().parents[2]
OVERRIDE = {"BootSourceOverrideEnabled": "Once", "BootSourceOverrideMode": "UEFI", "BootSourceOverrideTarget": "Cd"}
AUTH = "Basic " + base64.b64encode(b"test:loopback-only").decode()


class Controller(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def reply(self, status, body=b""):
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def authorize(self):
        if self.headers.get("Authorization") == AUTH:
            return True
        self.send_response(401)
        self.send_header("WWW-Authenticate", 'Basic realm="fixture"')
        self.end_headers()
        return False

    def do_PATCH(self):
        if not self.authorize():
            return
        document = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert document == {"Boot": OVERRIDE}
        self.server.calls.append(("PATCH", self.path))
        self.server.written.add(self.path)
        self.reply(202 if self.path.endswith("/async") else 403 if self.path.endswith("/rejected") else 204)

    def do_GET(self):
        if not self.authorize():
            return
        assert self.path in self.server.written
        self.server.calls.append(("GET", self.path))
        name = self.path.rsplit("/", 1)[1]
        boot = dict(OVERRIDE)
        if name == "continuous":
            boot["BootSourceOverrideEnabled"] = "Continuous"
        if name == "legacy":
            boot["BootSourceOverrideMode"] = "Legacy"
        if name == "pxe":
            boot["BootSourceOverrideTarget"] = "Pxe"
        if name == "missing":
            del boot["BootSourceOverrideMode"]
        document = {"@odata.id": "/redfish/v1/Systems/different" if name == "wrong-id" else self.path, "Boot": boot}
        self.reply(503 if name == "unread" else 200, json.dumps(document).encode())


def main():
    runner = ROOT / "target" / "release" / "gunbc"
    with tempfile.TemporaryDirectory() as directory:
        cert = Path(directory) / "cert.pem"
        key = Path(directory) / "key.pem"
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                        "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1,IP:127.0.0.2",
                        "-keyout", str(key), "-out", str(cert)], check=True, stderr=subprocess.DEVNULL)
        tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        tls.load_cert_chain(cert, key)
        with ThreadingHTTPServer(("127.0.0.1", 0), Controller) as first:
            port = first.server_port
            with ThreadingHTTPServer(("127.0.0.2", port), Controller) as second:
                for server in (first, second):
                    server.socket = tls.wrap_socket(server.socket, server_side=True)
                    server.calls, server.written = [], set()
                    threading.Thread(target=server.serve_forever, daemon=True).start()
                result = subprocess.run(
                    [runner, "run", "--source-root", "dag", "--source-root", "src/v2",
                     "--entry", "dag/test/fixture/nbd_boot_controller.dag", "--function", "probe_suite",
                     "--arg", f"port={port}"], cwd=ROOT, env={**os.environ, "CURL_CA_BUNDLE": str(cert)},
                    text=True, stdout=subprocess.PIPE,
                )
                assert result.returncode == 0, (result.returncode, result.stdout, first.calls, second.calls)
                for server, names in [(first, ["1", "other", "stale", "continuous", "legacy", "pxe", "missing", "async", "rejected", "unread"]), (second, ["2", "wrong-id"])]:
                    expected = [(method, f"/redfish/v1/Systems/{name}") for name in names
                                for method in (("PATCH",) if name in ("async", "rejected") else ("PATCH", "GET"))]
                    assert server.calls == expected, (server.calls, expected)
                print("12 cases passed on two loopback controllers; 12 PATCHes and 10 subsequent GETs.")


if __name__ == "__main__":
    main()
