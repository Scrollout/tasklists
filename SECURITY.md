# Security

## Report a vulnerability

Report privately. Do not open a public issue.

- Use GitHub private vulnerability reporting: Security tab → **Report a vulnerability**.
- Include the affected version or commit, the steps to reproduce, and the impact.

## Dependency time frames

Fix a vulnerable dependency within these time frames, counted from the day the advisory is
published (OWASP ASVS 5.0 V15.1.1):

| Severity | Fix within |
|----------|-----------|
| Critical | 7 days |
| High | 30 days |
| Medium, Low | 90 days |

Update outdated dependencies at least monthly (ASVS V15.2.1).

If a fix does not exist yet: record an ignore with a reason and an expiry date
(`deny.toml`, or a Trivy ignore file) and remove it when the fix ships.

## How the frames are checked

- `just lint` runs `cargo deny check` (advisories, licenses) and Trivy on `ui/package-lock.json`.
- Trivy in `just lint` fails on HIGH and CRITICAL only. Medium and Low findings are not gated:
  review them monthly with `just trivy-ui` after changing `--severity` locally, and fix them
  within 90 days.
- `just image-check` scans the API image for HIGH and CRITICAL findings.
