"""DHCP server for the AP client subnet (10.10.100.0/24).

Interim implementation pending the Rust port (Phase 4, AccessPoint/).
Bound to ap0 only via SO_BINDTODEVICE so eth0/wlan0 clients are unaffected.

Pool   : 10.10.100.100 - 10.10.100.199 (change POOL_START/POOL_END)
Gateway: 10.10.100.1
DNS    : 10.10.10.10
Lease  : 3600 s

Repo copy: internet/AccessPoint/alice-ap-dhcp.py
Installed to /usr/local/sbin/alice-ap-dhcp.py on the RPi.
"""
import socket
import struct
import time

GW = "10.10.100.1"
NETMASK = "255.255.255.0"
DNS = "10.10.10.10"
LEASE = 3600
POOL_START = 100
POOL_END = 199
IFACE = b"ap0"

leases = {}


def ip(i):
    return f"10.10.100.{i}"


def alloc(mac):
    now = time.time()
    if mac in leases and leases[mac][1] > now:
        return leases[mac][0]
    used = {v[0] for v in leases.values() if v[1] > now}
    for i in range(POOL_START, POOL_END + 1):
        if ip(i) not in used:
            leases[mac] = (ip(i), now + LEASE)
            return ip(i)
    return None


def parse_opts(data):
    opts = {}
    i = 240
    while i < len(data):
        c = data[i]
        if c == 255:
            break
        if c == 0:
            i += 1
            continue
        ln = data[i + 1]
        opts[c] = data[i + 2:i + 2 + ln]
        i += 2 + ln
    return opts


def build_reply(req, yiaddr, msgtype):
    xid = req[4:8]
    chaddr = req[28:44]
    pkt = struct.pack("!BBBBIHH4s4s4s4s16s64s128s",
                      2, 1, 6, 0, struct.unpack("!I", xid)[0],
                      0, 0x8000,
                      b"\x00\x00\x00\x00",
                      socket.inet_aton(yiaddr),
                      socket.inet_aton(GW),
                      b"\x00\x00\x00\x00",
                      chaddr, b"\x00" * 64, b"\x00" * 128)
    opts = (b"\x63\x82\x53\x63"
            + b"\x35\x01" + bytes([msgtype])
            + b"\x36\x04" + socket.inet_aton(GW)
            + b"\x33\x04" + struct.pack("!I", LEASE)
            + b"\x01\x04" + socket.inet_aton(NETMASK)
            + b"\x03\x04" + socket.inet_aton(GW)
            + b"\x06\x04" + socket.inet_aton(DNS)
            + b"\xff")
    return pkt + opts


def main():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
    s.setsockopt(socket.SOL_SOCKET, 25, IFACE)  # SO_BINDTODEVICE
    s.bind(("", 67))
    print("dhcp-throwaway v2 listening on ap0/67", flush=True)
    while True:
        data, _ = s.recvfrom(1024)
        if len(data) < 240 or data[0] != 1:
            continue
        try:
            opts = parse_opts(data)
        except Exception:
            continue
        if 53 not in opts:
            continue
        mtype = opts[53][0]
        mac = data[28:34]
        xid = struct.unpack("!I", data[4:8])[0]
        if mtype == 1:
            addr = alloc(mac)
            if addr:
                s.sendto(build_reply(data, addr, 2),
                         ("255.255.255.255", 68))
                print(f"OFFER {addr} to {mac.hex()} xid={xid:x}",
                      flush=True)
        elif mtype == 3:
            sid_ok = 54 not in opts or opts[54] == socket.inet_aton(GW)
            req_ip = socket.inet_ntoa(opts[50]) if 50 in opts else None
            addr = alloc(mac)
            if sid_ok and addr and (req_ip is None or req_ip == addr):
                s.sendto(build_reply(data, addr, 5),
                         ("255.255.255.255", 68))
                print(f"ACK {addr} to {mac.hex()} xid={xid:x}",
                      flush=True)


if __name__ == "__main__":
    main()
