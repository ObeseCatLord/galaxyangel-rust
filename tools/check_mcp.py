#!/usr/bin/env python3
"""只读健康检查：确认 IDA MCP server 能否握手、能否连上 IDA 的 13337 端口。

这不是一次性脚本 —— 环境出问题时重跑一遍即可定位是哪一层断了。
用法：python tools/check_mcp.py
"""
import json
import socket
import subprocess
import sys
import time

PY = r"C:\Users\Administrator\AppData\Local\Programs\Python\Python314\python.exe"
SERVER = r"C:\Users\Administrator\AppData\Local\Programs\Python\Python314\Lib\site-packages\ida_pro_mcp\server.py"
IDA_RPC = "http://127.0.0.1:13337"


def check_port(host: str, port: int) -> bool:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.settimeout(3)
        return s.connect_ex((host, port)) == 0


def rpc(msg: dict) -> bytes:
    # zeromcp 用 NDJSON（一行一个 JSON 对象），不是 LSP 的 Content-Length 分帧。
    # 用错分帧会让 server.py 在 dispatch 阶段抛异常退出。
    return json.dumps(msg).encode() + b"\n"


def main() -> int:
    print("=" * 60)
    print("1) IDA RPC 端口")
    ok = check_port("127.0.0.1", 13337)
    print(f"   127.0.0.1:13337 -> {'OK' if ok else 'FAIL'}")
    if not ok:
        print("   → IDA 没开，或 IDA 里的 MCP 插件没启用")
        return 1

    print("2) server.py 能否启动并回应 MCP initialize")
    proc = subprocess.Popen(
        [PY, SERVER, "--ida-rpc", IDA_RPC],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    try:
        init = {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "check_mcp", "version": "0"},
            },
        }
        proc.stdin.write(rpc(init))
        proc.stdin.flush()

        deadline = time.time() + 20
        buf = b""
        while time.time() < deadline:
            chunk = proc.stdout.read(1)
            if not chunk:
                break
            buf += chunk
            if b"serverInfo" in buf or b'"result"' in buf:
                break

        if b"serverInfo" in buf or b'"result"' in buf:
            print("   → 握手成功")
            print("   " + buf.decode(errors="replace")[:300].replace("\n", "\n   "))
            return 0

        print("   → 无有效响应")
        err = proc.stderr.read(2000).decode(errors="replace")
        if err:
            print("   stderr: " + err[:800])
        return 1
    finally:
        proc.kill()


if __name__ == "__main__":
    sys.exit(main())
