from __future__ import annotations

import os
import sys
import logging

logger = logging.getLogger(__name__)

SYSTEMD_UNIT_TEMPLATE = """[Unit]
Description=SmarterAID Orchestrator
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart={python} -m src.main
Restart=always
RestartSec=5
Environment=SMARTERAID_CONFIG={config_path}

[Install]
WantedBy=default.target
"""


def install_systemd_unit(config_path: str) -> str:
    unit_dir = os.path.expanduser("~/.config/systemd/user")
    os.makedirs(unit_dir, exist_ok=True)

    unit_content = SYSTEMD_UNIT_TEMPLATE.format(
        python=sys.executable,
        config_path=config_path,
    )

    unit_path = os.path.join(unit_dir, "smarteraidd-orchestrator.service")
    with open(unit_path, "w") as f:
        f.write(unit_content)

    logger.info(f"Systemd unit installed at {unit_path}")
    logger.info(
        "Enable with: systemctl --user enable --now smarteraidd-orchestrator.service"
    )
    return unit_path
