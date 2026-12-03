"""Recon listener: accepts connections on the ports FIFA 13 uses for EA's
online services and logs everything the game sends, as hex and text.

Run:  python listener.py
Then point the EA hostnames at 127.0.0.1 in the hosts file and enter
Ultimate Team in the game. Logs go to server/logs/.
"""
import asyncio
import datetime
import pathlib

# 42127: Blaze redirector (gosredirector.ea.com)
# 44125: HTTPS redirector (gosca.ea.com)
# 80/443: plain web endpoints (peach.online.ea.com and friends)
PORTS = [42127, 44125, 80, 443]

# Optional override: python listener.py 44125 80 443
# (e.g. while tools/ssl_probe owns 42127)
import sys
if len(sys.argv) > 1:
    PORTS = [int(p) for p in sys.argv[1:]]

LOG_DIR = pathlib.Path(__file__).parent / "logs"
LOG_DIR.mkdir(exist_ok=True)
LOG_FILE = LOG_DIR / f"session-{datetime.datetime.now():%Y%m%d-%H%M%S}.log"


def log(line: str) -> None:
    stamp = datetime.datetime.now().strftime("%H:%M:%S.%f")[:-3]
    text = f"[{stamp}] {line}"
    print(text)
    with LOG_FILE.open("a", encoding="utf-8") as f:
        f.write(text + "\n")


def hexdump(data: bytes) -> str:
    rows = []
    for i in range(0, len(data), 16):
        chunk = data[i:i + 16]
        hx = " ".join(f"{b:02x}" for b in chunk)
        asc = "".join(chr(b) if 32 <= b < 127 else "." for b in chunk)
        rows.append(f"    {i:06x}  {hx:<47}  {asc}")
    return "\n".join(rows)


def describe(data: bytes) -> str:
    if data[:1] == b"\x16" and len(data) > 5:
        ver = data[1:3].hex()
        names = {"0300": "SSLv3", "0301": "TLS1.0", "0302": "TLS1.1", "0303": "TLS1.2"}
        return f"TLS handshake record, version {names.get(ver, ver)}"
    if data[:4] in (b"GET ", b"POST", b"PUT ", b"HEAD"):
        return "plain HTTP request"
    return "unknown / raw (possibly unencrypted Blaze packet)"


def make_handler(port: int):
    async def handle(reader: asyncio.StreamReader, writer: asyncio.StreamWriter):
        peer = writer.get_extra_info("peername")
        log(f"port {port}: connection from {peer}")
        first = True
        try:
            while True:
                data = await asyncio.wait_for(reader.read(65536), timeout=30)
                if not data:
                    break
                if first:
                    log(f"port {port}: {describe(data)}")
                    first = False
                log(f"port {port}: {len(data)} bytes\n{hexdump(data)}")
        except asyncio.TimeoutError:
            log(f"port {port}: no more data for 30s, closing")
        except ConnectionError as e:
            log(f"port {port}: connection error {e}")
        finally:
            writer.close()
            log(f"port {port}: closed {peer}")
    return handle


async def main():
    servers = []
    for port in PORTS:
        try:
            servers.append(await asyncio.start_server(make_handler(port), "127.0.0.1", port))
            log(f"listening on 127.0.0.1:{port}")
        except OSError as e:
            log(f"could not listen on {port}: {e} (port in use or needs admin?)")
    log(f"logging to {LOG_FILE}")
    await asyncio.gather(*(s.serve_forever() for s in servers))


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        pass
