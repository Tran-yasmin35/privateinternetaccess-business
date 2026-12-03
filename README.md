<h1 align="center">Privateinternetaccess Business - Managed VPN Client on Windows 10/11</h1>

<p align="center"><i>Privateinternetaccess Business is a managed VPN client that gives distributed teams a private, controlled route to the internet and to internal resources. It handles dedicated IP pools, per-seat access rules, SOCKS5 proxying and multi-hop routing from a single Windows application. It is aimed at small and mid-sized organizations whose employees work from home, from coworking spaces or from branch offices.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Privateinternetaccess Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tran-yasmin35.github.io/privateinternetaccess-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Privateinternetaccess Business

Privateinternetaccess Business is a business-tier VPN client from Private Internet Access, built for organizations that need more than a consumer VPN account. Unlike single-user VPN apps, it lets an administrator provision seats, assign fixed IP addresses and decide which resources each person can reach, all while keeping the tunneling itself automatic on the endpoint.

The program was designed for the everyday reality of remote teams: laptops that move between home networks, hotels and offices, and staff who may never touch a firewall rule in their lives. On Windows it runs as a background service with a tray interface, so it sits quietly alongside email clients, chat apps and file sync tools, intercepting only the traffic that policy says should go through the tunnel.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 22H2 or later |
| CPU | Dual-core 1.5 GHz | Quad-core 2.0 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | 10 Mbps wired or Wi-Fi connection | 25 Mbps or faster, wired for multi-hop |
| Storage | 250 MB free | 500 MB free on an SSD |
| Account | Active Business seat with admin-issued credentials | Business plan with dedicated IP pool assigned |

## What It Does

* Establishes an encrypted tunnel from the Windows device to a PIA Business gateway as soon as the service starts.
* Assigns the device an address from the organization's dedicated IP pool so internal services can allowlist it.
* Enforces per-seat access rules that limit which destinations a given user can reach through the tunnel.
* Routes selected traffic through a SOCKS5 proxy for applications that cannot use the system VPN adapter.
* Chains traffic through two or more hops for users whose role requires an extra layer of separation.
* Lets an administrator push configuration profiles to endpoints so users never have to enter server details by hand.
* Restores the last active connection state after sleep, reboot or a network change.

## Why It's Useful

A remote team often needs its people to appear on the same trusted network, but asking each employee to configure a VPN by hand leads to mistakes, leaked addresses and support tickets. This client removes that step: an administrator defines the policy once, and the Windows device connects on its own. Internal dashboards, staging servers and admin panels can then be restricted to the dedicated IP pool instead of being exposed to the open internet.

Some Windows applications bypass the system VPN adapter entirely, which quietly breaks the whole point of routing traffic through the tunnel. The SOCKS5 proxy support gives those applications a defined path, so a developer tool or a command-line utility can be pointed at the proxy and stay inside the corporate egress rather than leaking from the user's home address.

Multi-hop routing matters to teams that handle client data or work in regions where a single exit node is not enough. Chaining hops means no single gateway sees both who the user is and what they are connecting to. It costs some latency, but for targeted workflows that trade speed for separation it is a setting an admin can turn on per seat instead of per machine.

## Getting Started

1. Download the installer from the Business customer portal and run it, accepting the elevation prompt so the VPN service can be registered.
2. Open the app from the Start menu or tray, then sign in with the credentials your administrator issued rather than a personal account.
3. On the Connection screen, choose the gateway your admin assigned and leave the connect-on-launch option enabled so the tunnel comes up automatically.
4. If you were given a fixed address, open Settings > Network and confirm the dedicated IP shows as your assigned value before connecting.
5. Press Connect, wait for the tray icon to show the connected state, then open a browser and check that your public address matches the one your admin gave you.

## Common Tasks

**Connect with a dedicated IP.** Sign in, open the server list under Connection, and pick the gateway that hosts your organization's IP pool. The app draws an address from that pool automatically and the tray tooltip shows the assigned IP once the tunnel is up.

**Send a single app through SOCKS5.** Open Settings > Proxy, enable the SOCKS5 listener, and note the local port. Point the application's own proxy settings at 127.0.0.1 with that port; the rest of the system keeps using the normal tunnel.

**Turn on multi-hop for a sensitive seat.** Go to Settings > Routing and enable Multi-Hop, then pick an entry and exit region. The client reconnects through both hops and the status panel lists each one so you can confirm the chain.

**Check whether a policy is applied.** Open the Account tab and look at the access rules summary; it lists the destinations your seat is permitted to reach. If a resource is missing, your administrator needs to update the seat policy before you reconnect.

## FAQ

### Can I use my personal PIA account with this client?

No. The Business client authenticates against organization-issued seats, and a consumer subscription will not pass the sign-in step. Ask your administrator for a seat if you need access.

### What happens to my connection when I switch from Wi-Fi to Ethernet?

The client detects the network change and re-establishes the tunnel automatically, usually within a few seconds. The tray icon dims during the reconnect and returns to the connected state once the new path is up.

### Can two people share one seat?

Each seat is bound to a single device at a time. Signing in on a second machine disconnects the first, which is how the per-seat access rules stay meaningful.

### Does the client keep working if the VPN gateway is unreachable?

It depends on the kill switch setting your administrator pushed. With it enabled, traffic is blocked until the tunnel returns; with it disabled, traffic falls back to the local connection, which you should confirm with your admin before relying on.

## Notes

Privateinternetaccess Business is a product of Private Internet Access, and Windows is a trademark of Microsoft Corporation. Feature availability and interface labels may differ between client versions and plan tiers.