# 05. Enable When Already Enabled

## Purpose

This test checks that `sshepherd enable`, on an agent that may already start,
says so without asking for administrator rights, because there is nothing to
change. It passes when the message matches, and Windows still shows the agent
running and starting at boot.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- Your ordinary test console, not one opened with **Run as administrator**:
  the last test's Cleanup had you open one, so go back to the test console. No
  elevated rights are needed.

## Setup

The agent is already enabled, and `enable` without `--elevate` has no rights to
change the service, so this test changes nothing and there is nothing to
record.

## Procedure

### 1. Enable the enabled agent, without --elevate

```powershell shell-windows
sshepherd enable
```

```text expected-result __reconstructed__
the SSH agent is already enabled
```

### 2. Confirm with Windows that nothing changed

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [05. Autostart](../05-autostart/README.md).
