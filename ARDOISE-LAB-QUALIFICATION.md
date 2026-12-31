# Private-use Windows lab: WacOS build-74 and per-user desktop behavior

31 December 2026 · Ardoise3967 / suvorovpravda

This is a noncommercial personal-lab contribution note. It is not a WacOS release, a derivative distribution, or a claim that WacOS supports Shell Launcher today. Upstream licensing, copyright and attribution are unchanged.

## Observations

- Official WacOS build-74 ZIP verified against the upstream SHA-256 and copied to an isolated Windows 11 Enterprise Evaluation x64 Hyper-V guest. The guest network was disconnected.
- WacOS was installed in a standard local test account. The installed shell processes ran in that account's session; a separate administrator session retained the normal Windows Explorer desktop.
- A fresh sign-in to the standard test account started WacOS automatically. The installer created an interactive, limited-privilege, per-user scheduled task, not a global administrator shell.
- A separate Microsoft Shell Launcher demonstration successfully used a harmless test shell for a standard account, restored it after exit, preserved the administrator's Explorer desktop and returned the standard account to Explorer after disabling and removing the test profile. The WacOS test was performed with Shell Launcher disabled.
- Restore checkpoints were kept. The lab session was shut down. No direct WacOS/Shell Launcher integration, production readiness or voice lifecycle is asserted.

## Relation to upstream work

- [#1719](https://github.com/renzyxreal/WacOS/issues/1719): [a separate patch branch](https://github.com/suvorovpravda/WacOS/tree/fix/siri-codex-path-1719) has four passing Windows resolver tests and a successful Shell build in [CI](https://github.com/suvorovpravda/WacOS/actions/runs/53019856040). A subsequent [Windows launch smoke](https://github.com/suvorovpravda/WacOS/actions/runs/53039565487) passed three synthetic end-to-end checks for the actual resolver, quote/arguments/stdin through cmd.exe, and nonzero exit propagation, using only a fake CLI. The patched binary has not yet been functionally tested in this guest. The build-74 installer result does not qualify the patch.
- [#1720](https://github.com/renzyxreal/WacOS/issues/1720): long-term collaboration proposal.
- [#1421](https://github.com/renzyxreal/WacOS/issues/1421): experimental shell startup issue. [#60](https://github.com/renzyxreal/WacOS/issues/60): earlier discussion of replacing Explorer; [#1518](https://github.com/renzyxreal/WacOS/issues/1518): restart lifecycle issue.

The current working path is WacOS with its own user-scoped startup task and normal Explorer behavior. Do not layer a second startup method over this setup. Research a documented, opt-in lifecycle that preserves ordinary Windows recovery, default administrator access, owner control, and safe failure behavior before proposing a narrowly scoped Windows-tested upstream change. No lock-screen replacement, authentication bypass, remote access or removal of recovery is proposed.

No source or binary redistribution outside the existing upstream-authorized fork; no commercial use intended or authorized.
