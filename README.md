<h1 align="center">Devolutions Remote Desktop Manager - Secured Connection and Credential Vault for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Devolutions Remote Desktop Manager - remote connection manager, credential vault, session centralization, RDP and SSH launcher</i></p>

<p align="center"><img src="./assets/cover.png" alt="Devolutions Remote Desktop Manager on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://jiangtanvi1993.github.io/devolutions-remote-desktop-manager/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Devolutions Remote Desktop Manager

Devolutions Remote Desktop Manager is a Windows application from Devolutions that stores remote connections, credentials, and session settings in a single secured vault. It supports RDP, SSH, VPN, and web sessions across IT teams and shared data sources.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.4 GHz quad-core |
| RAM | 4 GB | 8 GB or more |
| Network | Broadband connection for remote sessions | Wired or stable Wi-Fi, low latency |
| Storage | 500 MB free space | 1 GB free space on SSD |
| Data source | Local SQLite data source | Shared SQL Server or Devolutions Server |

## Recipes

### Recipe 1: Create an RDP session entry

Add a reusable remote desktop connection to the active vault.

1. Select the target folder in the Navigation pane and click **New Entry**.
2. Choose **Session** then **Remote Desktop (RDP)**.
3. Enter the hostname in the **Host** field and set the username.
4. Link a stored credential under the **Credentials** tab, then click **Save**.

**Gotcha:** Saving without a linked credential prompts for the password on every launch and skips vault auditing.

### Recipe 2: Store a credential in the vault

Save a username and password so sessions and tools can reference it.
​
1. Open **New Entry** and select **Credential Entry**.
2. Type a descriptive **Name**, the **Username**, and the **Password**.
3. Pick the private vault in the **Destination** field.
4. Click **Save** and confirm the master key prompt if it appears.

**Gotcha:** A credential created in a personal vault is invisible to teammates on a shared data source, so pick the destination deliberately.

### Recipe 3: Launch sessions through a VPN tunnel

Route a connection through a predefined VPN entry instead of connecting manually.

1. Create or open a **VPN** entry for the target network and save it.
2. Open the session entry that needs the tunnel.
3. On the **VPN** tab, set the **VPN** dropdown to your VPN entry.
4. Save, then double-click the session to launch the tunnel and connection together.

**Gotcha:** If the VPN entry already has an active tunnel, the session attaches to it and closing the session does not tear the tunnel down.

### Recipe 4: Import connections from an RDP file collection

Bring existing .rdp files into the vault in bulk.

1. Go to **File > Import > Import from RDP files** (or the **Import** button on the ribbon).
2. Select the folder that holds your .rdp files.
3. Choose the destination folder inside the vault.
4. Review the preview list and click **Import**.

**Gotcha:** Imported entries keep the credentials embedded in the original .rdp file, so relink them to vault credentials afterward.

### Recipe 5: Set up role-based access on a shared data source

Control which vault entries a team member can see or edit.

1. Open **Administration > Data Sources** and edit the shared data source.
2. Switch to the **Security** section and open **Roles**.
3. Create a role, then add users or groups to it.
4. Assign entry-level permissions (**Read**, **Execute**, **Write**) and save.

**Gotcha:** Permissions inherit from parent folders, so a role that looks read-only can still grant write access through a parent grant.

### Recipe 6: Back up the vault data source
​
Keep a portable copy of entries and credentials before changes.

1. Go to **File > Backup** (or **Administration > Backup** for a shared data source).
2. Choose the backup type and a destination path outside the data source folder.
3. Set an optional password on the backup file.
4. Click **Backup** and verify the output file exists.

**Gotcha:** A backup of a shared SQL data source captures structure and entries but not the SQL Server logins, so keep those separately.

## FAQ

### How do I switch between multiple data sources in Remote Desktop Manager?
​
Use the data source selector at the bottom right of the window, or go to **File > Data Sources** and pick the source. Each source keeps its own entries, credentials, and settings.

### Can Remote Desktop Manager open sessions in an external application?
​
Yes. Set the **Display** or **Launch** option on a session entry to use an external client, then point it to the executable path. Useful for tools RDM does not host natively.

### Where are credentials stored when I use a local data source?

In the local data source file, encrypted with your master key. You set that master key when you first create the data source, and it is required at unlock.

### How do I share a single session entry with a teammate?

Export it via **Export > Selected Entries** to an RDM or .rdm file, or place it in a shared data source folder the teammate can access. Vault credentials still require permission.

## Notes

Devolutions Remote Desktop Manager and Devolutions Server are trademarks of Devolutions Inc. Windows is a trademark of Microsoft Corporation. This page is an independent guide and is not affiliated with or endorsed by Devolutions.

<!-- m:f6c0ffd695 -->
