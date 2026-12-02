# Running Agent Setup

> [!PURPOSE]
>
> Checks that the agent is running and starts at boot, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) requires, so a test can show its command changed nothing.
>
> It changes nothing, so it has no teardown doc.

### 1. Check the agent is running and starts at boot

> [!WHY]
>
> The test compares the agent's state afterwards with this one.

```powershell shell-windows
& {
    $service = Get-Service ssh-agent
    if ($service.Status -ne 'Running' -or "$($service.StartType)" -ne 'Automatic') { throw "the agent is $($service.Status) $($service.StartType); this test needs it Running Automatic" }
    "$($service.Status) $($service.StartType)"
}
```

> [!WARNING]
>
> If it stopped, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result
Running Automatic
```
