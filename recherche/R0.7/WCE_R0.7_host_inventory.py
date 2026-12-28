#!/usr/bin/env python3
"""Read-only, deliberately limited ArchiOS laboratory host inventory."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess

CONFIG_KEYS = [
    "NTSYNC", "IA32_EMULATION", "SECCOMP", "SECCOMP_FILTER", "SECURITY",
    "SECURITY_LANDLOCK", "USER_NS", "PID_NS", "NET_NS", "CGROUPS",
    "MODULES", "MODULE_SIG", "MODULE_SIG_FORCE", "BLK_DEV_DM", "DM_VERITY",
    "FS_VERITY", "SECURITY_LOCKDOWN_LSM", "EFI", "EFI_STUB", "TCG_TPM",
    "DRM", "BTRFS_FS", "EXT4_FS", "OVERLAY_FS", "SECURITY_SELINUX",
    "SECURITY_APPARMOR",
]

def get_kernel_config():
    path = Path("/proc/config.gz")
    try:
        with gzip.open(path, "rt") as f:
            lines = f.read().splitlines()
        provenance = "proc_config"
    except (OSError, EOFError):
        path = Path("/boot/config-" + platform.release())
        try:
            lines = path.read_text().splitlines()
            provenance = "boot_config"
        except OSError:
            return "unavailable", {key: "unknown" for key in CONFIG_KEYS}
    enabled = {}
    for line in lines:
        match = re.fullmatch(r"CONFIG_(\w+)=(.*)", line)
        if match:
            enabled[match[1]] = match[2]
        match = re.fullmatch(r"# CONFIG_(\w+) is not set", line)
        if match:
            enabled[match[1]] = "n"
    # An absent symbol is not proven disabled; its dependencies may hide it.
    return provenance, {key: enabled.get(key, "unknown") for key in CONFIG_KEYS}

def efivar_status():
    efi = Path("/sys/firmware/efi")
    if not efi.is_dir():
        return {"efi_visible": False, "secure_boot": "unknown"}
    value = efi / "efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"
    try:
        data = value.read_bytes()
        status = {0: "disabled", 1: "enabled"}.get(data[4], "unknown") if len(data) == 5 else "unknown"
    except OSError:
        status = "unknown"
    return {"efi_visible": True, "secure_boot": status}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--probe", required=True, type=Path,
                        help="path to the locally compiled, trusted R0.7 probe")
    args = parser.parse_args()
    source, config = get_kernel_config()
    result = subprocess.run([str(args.probe.resolve())], capture_output=True, text=True,
                            check=False, timeout=20)
    rows = [json.loads(line) for line in result.stdout.splitlines() if line.strip()]
    report = {
        "scope": "current Linux sandbox only; no boot, driver, Wine or physical hardware qualification",
        "kernel": platform.release(), "architecture": platform.machine(),
        "kernel_config_source": source, "config": config,
        "runtime_visibility": {
            **efivar_status(),
            "ntsync_device_visible": Path("/dev/ntsync").exists(),
            "tpm_devices_visible": any(Path("/dev").glob("tpm[0-9]*")) or any(Path("/dev").glob("tpmrm[0-9]*")),
            "drm_render_nodes_visible": any(Path("/dev/dri").glob("renderD*")),
            "cgroup_v2_controllers_visible": Path("/sys/fs/cgroup/cgroup.controllers").is_file(),
            "lsm_list_visible": Path("/sys/kernel/security/lsm").is_file(),
        },
        "commands_visible": {name: shutil.which(name) is not None for name in (
            "bwrap", "bootc", "ostree", "rpm-ostree", "mokutil", "sbctl", "systemd-measure", "wine")},
        "probe_binary_sha256": hashlib.sha256(args.probe.read_bytes()).hexdigest(),
        "probe_exit": result.returncode, "probes": rows,
    }
    print(json.dumps(report, indent=2))
    return result.returncode

if __name__ == "__main__":
    raise SystemExit(main())
