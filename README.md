<h1 align="center">Privateinternetaccess Pro - Encrypted VPN Client for Windows 10/11</h1>

<p align="center"><i>Privateinternetaccess Pro is a Windows VPN client that tunnels traffic through global servers, masks the public IP, and supports per-app split tunneling. This page documents requirements, configuration paths, protocol behavior, shortcuts, CLI flags, and fixes for common Windows 10/11 connection faults.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-23a5d5?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Privateinternetaccess Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://worksstudioeast315.github.io/privateinternetaccess-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#protocol-comparison">Protocol Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Privateinternetaccess Pro runs as a Windows service plus a tray client, so tunnels can be established before user logon and persist across desktop sessions.

### What It Does
Routes IPv4 and IPv6 traffic from selected adapters through an encrypted WireGuard or OpenVPN tunnel, rewrites DNS to the provider's resolvers, and blocks outbound traffic when the tunnel drops if the kill switch is enabled.

### Who It Is For
Remote workers on untrusted Wi-Fi, users who need region-specific egress IPs for testing, and administrators deploying a fixed server list and split-tunnel policy to managed Windows endpoints.

### What Ships in the Build
The MSI installs the client UI, the background service, a split-tunnel driver, and a CLI helper. Managed deployments can push a preconfigured settings file and server list during install.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 23H2 or later |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 4 GB |
| Display | 1024x768 | 1920x1080 |
| Storage | 250 MB free | 500 MB free |
| Network | Wired or Wi-Fi adapter with TAP/WireGuard driver support | Ethernet with stable low-latency uplink |

## Key Features

* **WireGuard Tunneling** , establishes a kernel-mode tunnel with lower handshake overhead than the legacy OpenVPN path.
* **Kill Switch** , drops all non-tunnel traffic when the service detects a dropped session.
* **Split Tunneling** , routes only selected applications or subnets through the tunnel, leaving local traffic direct.
* **Server Selector** , lists global locations with current latency estimates and lets you pin favorites.
* **DNS Leak Protection** , forces queries to the provider resolvers and rejects fallback to ISP DNS.
* **Auto-Connect Rules** , triggers a tunnel on untrusted Wi-Fi SSIDs or on boot.
* **Port Forwarding** , requests a forwarded port on supported server locations for inbound services.
* **CLI Helper** , connects, disconnects, and switches regions from scripts and scheduled tasks.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\PrivateinternetaccessPro\settings.json` | User preferences, protocol choice, autostart, and split-tunnel app list |
| `%LOCALAPPDATA%\PrivateinternetaccessPro\logs\` | Rotating client and service logs |
| `%PROGRAMDATA%\PrivateinternetaccessPro\servers.json` | Cached server list and latency measurements |
| `%PROGRAMDATA%\PrivateinternetaccessPro\policy\` | Machine-wide split-tunnel and kill switch policy for managed endpoints |
| `%PROGRAMDATA%\PrivateinternetaccessPro\wg\` | Generated WireGuard interface configs, cleared on disconnect |
| `%LOCALAPPDATA%\PrivateinternetaccessPro\cache\` | Account token cache and UI assets |

| Setting | Default | Notes |
|---|---|---|
| Protocol | WireGuard | Switch to OpenVPN UDP if the network blocks WireGuard |
| Kill Switch | Off | Enable for untrusted networks, tested against adapter changes |
| Auto-Connect on Boot | On | Service starts tunnel before user logon |
| Split Tunneling | Off | Per-app include or exclude list, one mode per profile |
| Update Channel | Stable | Beta publishes earlier protocol fixes |
| Log Level | Info | Set Debug only while reproducing a fault |
| Telemetry | Off | Sends anonymous diagnostics only when opted in |

## Protocol Comparison

| Protocol | Port | Typical Throughput | Handshake Time | When to Pick |
|---|---|---|---|---|
| WireGuard | UDP 1337 | 700 to 950 Mbps | Under 100 ms | Default for most links and low-latency work |
| OpenVPN UDP | UDP 1194 | 300 to 500 Mbps | 300 to 600 ms | Networks that throttle or block WireGuard |
| OpenVPN TCP | TCP 443 | 150 to 300 Mbps | 400 to 800 ms | Restrictive networks that only allow 443 |
| IKEv2 | UDP 500/4500 | 400 to 700 Mbps | 150 to 300 ms | Mobile hotspots and frequent adapter changes |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Connect or disconnect | `Ctrl+Shift+C` |
| Open server selector | `Ctrl+Shift+S` |
| Cycle to next favorite server | `Ctrl+Shift+N` |
| Toggle kill switch | `Ctrl+Shift+K` |
| Open split-tunnel settings | `Ctrl+Shift+T` |
| Show or hide main window from tray | `Ctrl+Shift+H` |
| Copy current public IP | `Ctrl+Shift+I` |
| Open log folder | `Ctrl+Shift+L` |
| Open preferences | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--connect` | none | Connects using the last selected server and protocol |
| `--server` | region code | Targets a specific location, for example `us-east` |
| `--protocol` | `wg`, `ovpn-udp`, `ovpn-tcp`, `ikev2` | Overrides the configured protocol for this run |
| `--killswitch` | `on`, `off` | Sets kill switch state before connecting |
| `--status` | none | Prints connection state and current egress IP as JSON |
| `--disconnect` | none | Tears down the active tunnel and restores DNS |
| `--diagnostics` | output path | Writes a connectivity report bundle to the given folder |

```
"PrivateinternetaccessPro.exe" --server us-east --protocol wg --killswitch on --connect
```

| Exit Code | Meaning |
|---|---|
| 0 | Command completed successfully |
| 2 | Authentication failed or account token expired |
| 3 | Tunnel could not be established on the chosen protocol |
| 4 | Requested server or region unavailable |
| 5 | Permission denied, helper requires administrator |

## Troubleshooting

### Tunnel Connects but No Traffic Flows
The client reports Connected yet browsers time out on every site.
1. Run `ping` by hostname to confirm DNS resolves through the tunnel resolvers.
2. Disable IPv6 on the active adapter temporarily and retest.
3. Switch from WireGuard to OpenVPN UDP to rule out MTU fragmentation.
4. Lower the tunnel MTU to 1380 in settings and reconnect.

### Kill Switch Locks Out Local Network
After a dropped session, SMB shares and printers stop responding even after reconnecting.
1. Disable the kill switch, then disconnect and reconnect.
2. Add the local subnet to the split-tunnel exclusion list.
3. Confirm the split-tunnel driver is loaded from Services.
4. Re-enable the kill switch and verify local traffic is excluded.

### Service Fails to Start at Boot
The background service does not autostart, and the tray icon shows Disconnected.
1. Check the service state in `services.msc` and note the error code.
2. Confirm the client was not installed without the service component.
3. Verify antivirus is not blocking the WireGuard or TAP driver.
4. Set the service to Automatic (Delayed Start) and reboot once.

### Port Forwarding Stops Working
The forwarded port reports closed after a reconnect or server change.
1. Re-check the port map on the current server, since forwarded ports are per-server.
2. Reconnect to a server that supports forwarding.
3. Confirm Windows Firewall allows inbound traffic on the forwarded port.
4. Release and re-request the port from the client UI.

## FAQ

### Can split tunneling include only one application instead of excluding it?
Yes. Set the split-tunnel mode to Include and add the executable path; only that process is routed through the tunnel, and all other traffic stays direct.

### Which adapter handles DNS when kill switch is active?
The client writes its resolvers to the tunnel adapter and blocks fallback queries. If the tunnel drops, DNS queries are dropped rather than leaked to the ISP.

### Does the CLI helper require administrator rights?
Connect and disconnect work for the current user when the service is running. Changing kill switch, split-tunnel policy, or drivers requires an elevated prompt.

## Notes

Privateinternetaccess Pro is a commercial product; Private Internet Access and related marks are trademarks of their respective owners. Feature availability, protocol behavior, and default paths may change between releases.