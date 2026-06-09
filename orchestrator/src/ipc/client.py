from __future__ import annotations

import asyncio
import logging

logger = logging.getLogger(__name__)


class IpcClient:
    def __init__(self, socket_path: str):
        self.socket_path = socket_path
        self.reader: asyncio.StreamReader | None = None
        self.writer: asyncio.StreamWriter | None = None

    async def connect(self) -> None:
        # 50MB buffer limit for large base64 screenshot messages
        self.reader, self.writer = await asyncio.open_unix_connection(
            self.socket_path, limit=50 * 1024 * 1024
        )
        logger.info(f"Connected to daemon at {self.socket_path}")

    async def disconnect(self) -> None:
        if self.writer:
            self.writer.close()
            await self.writer.wait_closed()
            self.reader = None
            self.writer = None

    async def send(self, data: str) -> None:
        """Send a raw JSON message (newline-terminated)."""
        if not self.writer:
            raise RuntimeError("Not connected")
        self.writer.write((data + "\n").encode())
        await self.writer.drain()

    async def receive_raw(self) -> str:
        """Receive one line (JSON) from the daemon."""
        if not self.reader:
            raise RuntimeError("Not connected")
        line = await self.reader.readline()
        if not line:
            raise ConnectionError("IPC connection closed")
        return line.decode().strip()

    def is_connected(self) -> bool:
        return self.writer is not None and not self.writer.is_closing()
