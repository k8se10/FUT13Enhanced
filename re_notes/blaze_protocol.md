# Blaze protocol — FIFA 13 PC

What's confirmed live against `fifa13.exe`, and what's still assumed. Each entry says which.

## Transport
- **Redirector:** `gosredirector.ea.com:42127`, SSLv3, RC4-SHA preferred. **Confirmed 2026-12-03:** the game accepts `blaze-ssl-async` 0.4.0's built-in certificate (the ProtoSSL check is passed).
- **Main server:** wherever the redirector reply points. Our server uses `127.0.0.1:10041`, plain TCP (`SECU=0`). **Not yet confirmed live.**

## Packet header (12 bytes, big-endian u16 fields)
`length, component, command, error, type/flags, id`
- **Type:** `0x0000` request, `0x1000` response, `0x2000` notify, `0x3000` error. Flag `0x0010` means extended length (+u16 high bits). **Confirmed:** `length=179` matched the body of the first request. Response type and the extended-length flag are still assumed.

## TDF body
- **Tags:** 3 bytes = 4 × 6-bit chars (char − 0x20). Confirmed: `8b 39 2b` = `BSDK`.
- **Types:** 0 int (varint: bit7 continue, bit6 sign, 6 bits, then 7-bit groups), 1 string (varint length incl. NUL), 3 struct (0x00 terminated), 6 union (key byte, `0x7F` = unset). Confirmed in the first request: int, string, union-unset. The rest are assumed from Blaze 3.

## Captured requests

### Redirector::getServerInstance (comp 0x0005, cmd 0x0001) — 2026-12-03
```
BSDK = "3.19.3.0"            Blaze SDK version
BTIM = "Jan 18 2013 18:14:19" build time
CLNT = "FIFA13"
CLTP = 0                     client type
CSKU = 4
DSDK = "FIFAPC"
ENV? = "1217703"             (tag 8f6972; decode in the logs)
LSDK = "8.18.3.0"            (tag 93392b)
NAME = "prod"                (tag 96ed80)
PLAT? union = unset          (tag 9b0a64)
?    = int                   (tag b2f8c0)
SERV? = "fifa-2013-pc"       (tag ba1b65)
?    = "Windows"             (tag c2c874)
?    = "standardSecure_v3"   (tag c32be6)
```
(The decoded tag names are printed in the server log; this list will be corrected from it.)

**Our reply** (assumed layout, from the Blaze 3 ServerInstanceInfo shape):
`ADDR union(0){ VALU{ HOST "127.0.0.1", IP 2130706433, PORT 10041 } }, SECU 0, XDNS 0`
