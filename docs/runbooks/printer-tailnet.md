# Printer access over Tailscale

The print workflow still runs on the printer LAN runner. This plan reads inventory only. It neither publishes routes nor changes the tailnet policy.

From the repository root, generate the proposed host routes with

```sh
gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/fleet/printer_tailnet.dag --function main
```

The input is the same owned printer list and LAN address lookup that delivery uses. The output is a comma-separated list of individual IPv4 host prefixes. A missing, ambiguous, duplicate, malformed or non-private address blocks the entire plan. Keep these addresses reserved for the printers. Reconcile changes before reassigning a printer address.

## Network rollout

1. Choose an approved [subnet router](https://tailscale.com/docs/features/subnet-routers) with confirmed access to both printers. The current printer runner is a candidate. The separate site router advertises a different LAN. Check forwarding, route overlap and existing advertisements before applying changes.
2. Add the generated host routes to that gateway's existing advertised routes. Preserve unrelated advertisements. Approve only these host routes on the selected gateway. Avoid granting every router permission to advertise the printer LAN.
3. Check [tailnet grants](https://tailscale.com/docs/reference/syntax/grants) for the intended clients. The repository's member rule and tagged CI rule are different. Keep CI quarantine intact. Give designated print workers a separately reviewed identity if needed. Account for MQTT over TLS and both control and passive data transfers for FTPS.
4. Verify route acceptance on each intended client, particularly Linux. Check for competing local routes. With an authorized print worker, verify the expected printer identity and telemetry, then the normal checked file transfer with start withheld. Confirm ordinary CI workers still lack printer access.
5. Roll back by withdrawing just the new routes and any associated grants. Keep existing printer assignments until the transition is verified.

## Scheduling

Reachability alone cannot move an in-flight print request. Preparation saves an artifact path and request record on the runner host. Start uses a local claim, operator approval and matching printer state. Keep both passes on that host until all executors can share a single authoritative request and start record and verify the exact prepared bytes. Never dispatch a second start to compensate for a missing receipt.
