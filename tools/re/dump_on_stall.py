"""Write a full-memory minidump of fifa13.exe shortly after the game sends
Authentication::loginPersona (i.e. while it is stalled waiting for whatever
it expects next). No debugger is attached: MiniDumpWriteDump just reads the
process memory, the same as Task Manager's "Create dump file".

The dump is for offline static analysis of the protocol code only.

Usage: python -I dump_on_stall.py [delay_seconds]
Output: D:\\FUT 13\\dumps\\fifa13-stall-<time>.dmp
"""
import ctypes
import ctypes.wintypes as wt
import glob
import os
import subprocess
import sys
import time

LOG_GLOB = os.path.join(os.environ.get("APPDATA", ""), "FUT13Enhanced", "logs", "blaze-*.log")
OUT_DIR = r"D:\FUT 13\dumps"
TRIGGER = "Authentication::loginPersona"
DELAY = float(sys.argv[1]) if len(sys.argv) > 1 else 5.0

PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
PROCESS_DUP_HANDLE = 0x0040
GENERIC_WRITE = 0x40000000
CREATE_ALWAYS = 2
FILE_ATTRIBUTE_NORMAL = 0x80
# MiniDumpWithFullMemory | MiniDumpWithHandleData | MiniDumpWithThreadInfo
#  | MiniDumpWithFullMemoryInfo | MiniDumpWithUnloadedModules
DUMP_FLAGS = 0x2 | 0x4 | 0x1000 | 0x800 | 0x20

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
dbghelp = ctypes.WinDLL("dbghelp", use_last_error=True)
k32.OpenProcess.restype = wt.HANDLE
k32.CreateFileW.restype = wt.HANDLE
dbghelp.MiniDumpWriteDump.argtypes = [wt.HANDLE, wt.DWORD, wt.HANDLE, wt.DWORD,
                                      ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]


def log(msg):
    print(time.strftime("[%H:%M:%S] ") + msg, flush=True)


def find_pid():
    out = subprocess.run(["tasklist", "/FI", "IMAGENAME eq fifa13.exe", "/FO", "CSV", "/NH"],
                         capture_output=True, text=True).stdout
    for line in out.splitlines():
        parts = [p.strip('"') for p in line.split('","')]
        if parts and parts[0].lower() == "fifa13.exe":
            return int(parts[1])
    return None


def latest_log():
    logs = glob.glob(LOG_GLOB)
    return max(logs, key=os.path.getmtime) if logs else None


def write_dump(pid):
    os.makedirs(OUT_DIR, exist_ok=True)
    path = os.path.join(OUT_DIR, time.strftime("fifa13-stall-%Y%m%d-%H%M%S.dmp"))
    hp = k32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_DUP_HANDLE, False, pid)
    if not hp:
        log(f"OpenProcess failed: error {ctypes.get_last_error()}")
        return None
    hf = k32.CreateFileW(path, GENERIC_WRITE, 0, None, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, None)
    if hf == wt.HANDLE(-1).value:
        log(f"CreateFile failed: error {ctypes.get_last_error()}")
        k32.CloseHandle(hp)
        return None
    ok = dbghelp.MiniDumpWriteDump(hp, pid, hf, DUMP_FLAGS, None, None, None)
    err = ctypes.get_last_error()
    k32.CloseHandle(hf)
    k32.CloseHandle(hp)
    if not ok:
        log(f"MiniDumpWriteDump failed: error {err}")
        return None
    log(f"dump written: {path} ({os.path.getsize(path) / 1e6:.0f} MB)")
    return path


def main():
    log(f"waiting for '{TRIGGER}' in the newest server log, then dumping after {DELAY}s")
    seen = 0
    path = latest_log()
    if path:
        with open(path, encoding="utf-8", errors="replace") as f:
            seen = sum(1 for line in f if TRIGGER in line)
    while True:
        time.sleep(0.5)
        path = latest_log()
        if not path:
            continue
        with open(path, encoding="utf-8", errors="replace") as f:
            count = sum(1 for line in f if TRIGGER in line)
        if count > seen:
            log(f"trigger seen in {os.path.basename(path)}; dumping in {DELAY}s")
            time.sleep(DELAY)
            pid = find_pid()
            if not pid:
                log("fifa13.exe not running")
                return
            write_dump(pid)
            return


if __name__ == "__main__":
    main()
