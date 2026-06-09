import asyncio
import json
import os
from src.ipc.protocol import build_client_message, DisplayMessage, Suggestion


class FakeUnixServer:
    """Minimal fake Unix socket server for testing the client."""

    def __init__(self, path: str):
        self.path = path
        self.server = None

    async def start(self):
        if os.path.exists(self.path):
            os.unlink(self.path)
        self.server = await asyncio.start_unix_server(
            self._handle_client, self.path
        )

    async def _handle_client(self, reader, writer):
        # Send heartbeat on connect
        hb = json.dumps({"type": "heartbeat"})
        writer.write(hb.encode() + b"\n")
        await writer.drain()

        # Read one message
        data = await reader.readline()
        if data:
            msg = json.loads(data.decode())
            if msg.get("type") == "display":
                response = json.dumps({"type": "heartbeat"})
                writer.write(response.encode() + b"\n")
                await writer.drain()
        writer.close()

    async def stop(self):
        if self.server:
            self.server.close()
        if os.path.exists(self.path):
            os.unlink(self.path)


def test_client_sends_display():
    sock_path = "/tmp/test_smarteraidd_client.sock"

    async def run():
        server = FakeUnixServer(sock_path)
        await server.start()

        from src.ipc.client import IpcClient
        from src.ipc.protocol import CaptureMessage, parse_server_message
        client = IpcClient(sock_path)
        await client.connect()

        # Read initial heartbeat
        raw = await client.receive_raw()
        msg = parse_server_message(raw)
        assert isinstance(msg, CaptureMessage) is False  # should be heartbeat

        # Send display message
        display_msg = DisplayMessage(
            suggestions=[Suggestion(id="1", text="test", priority=1, level="info")],
        )
        await client.send(build_client_message(display_msg))

        await client.disconnect()
        await server.stop()

    asyncio.run(run())
