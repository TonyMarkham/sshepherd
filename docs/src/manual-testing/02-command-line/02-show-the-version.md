# 02. Show The Version

## Purpose

This test checks that `sshepherd --version` prints sshepherd's name and
version on standard output. It passes when the line below shows, and it stays
with standard error hidden.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- An ordinary console. No elevated rights are needed.

## Setup

This test only reads the version, so there is nothing to record.

## Procedure

### 1. Show the version

```powershell shell-windows
sshepherd --version
```

> [!NOTE]
>
> The version is the one in the workspace's `Cargo.toml`, so it changes when the
> project's version does.

```text expected-result
sshepherd 0.1.0
```

### 2. Check the version is on standard output

```powershell shell-windows
sshepherd --version 2>$null
```

```text expected-result
sshepherd 0.1.0
```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [03. An Unknown Command Is Named](03-unknown-command-is-named.md).
