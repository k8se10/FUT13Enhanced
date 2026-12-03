"""Log any UDP datagrams the game sends (e.g. QoS probes to ping sites).

Usage: python -I udp_listener.py [port ...]   (default 17502)
"""
import datetime
import socket
import sys
import threading

ports = [int(p) for p in sys.argv[1:]] or [17502]
log_path = r"D:\FUT 13\server\logs\udp-" + datetime.datetime.now().strftime("%Y%m%d-%H%M%S") + ".log"


def log(msg):
    line = datetime.datetime.now().strftime("[%H:%M:%S.%f")[:-3] + "] " + msg
    print(line, flush=True)
    with open(log_path, "a", encoding="utf-8") as f:
        f.write(line + "\n")


def serve(port):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", port))
    log(f"udp listening on 127.0.0.1:{port}")
    while True:
        data, addr = s.recvfrom(65535)
        log(f"udp {port} <<< {len(data)} bytes from {addr}: {data[:96].hex()}")


for p in ports:
    threading.Thread(target=serve, args=(p,), daemon=True).start()
threading.Event().wait()
