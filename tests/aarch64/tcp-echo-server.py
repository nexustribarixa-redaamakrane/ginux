#!/usr/bin/env python3
"""Single-connection TCP echo server for the Ginux AArch64 smoke test.

QEMU user networking maps the guest's gateway (10.0.2.2) to the host
loopback, so the guest connects here as 10.0.2.2:<port>.
"""
import socket
import sys

port = int(sys.argv[1]) if len(sys.argv) > 1 else 12345

server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
server.bind(("127.0.0.1", port))
server.listen(1)
server.settimeout(300)
try:
    connection, _ = server.accept()
    connection.settimeout(30)
    try:
        received = b""
        while len(received) < 9:
            chunk = connection.recv(64)
            if not chunk:
                break
            received += chunk
            connection.sendall(chunk)
    finally:
        connection.close()
finally:
    server.close()
