# 04. Autostart Already On

## Purpose

This test checks that `sshepherd autostart on`, on an agent that already
starts by itself, says so without asking for administrator rights, because
there is nothing to change. It passes when the message matches, and Windows
still shows startup type Automatic.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- Your ordinary test console, not one opened with **Run as administrator**:
  the last test's Cleanup had you open one, so go back to the test console. No
  elevated rights are needed.

## Setup

Autostart is already on, and `autostart` without `--elevate` has no rights to
change the service, so this test changes nothing and there is nothing to
record.

## Procedure

### 1. Turn autostart on, without --elevate

```powershell shell-windows
sshepherd autostart on
```

```text expected-result __reconstructed__
the SSH agent already starts by itself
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

Go on to [05. Autostart Refuses A Disabled Agent](05-autostart-refuses-a-disabled-agent.md).
