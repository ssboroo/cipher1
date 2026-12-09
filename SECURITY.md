# Security Policy

CIPHER-1 is experimental research software. No release is currently certified or recommended for protecting production data.

## Reporting a vulnerability

Do not publish exploit details or attach confidential data in public issues. Use GitHub's **Report a vulnerability** feature (Security tab) when private vulnerability reporting is enabled. If it is unavailable, contact the repository maintainers privately through their GitHub profile and request a secure reporting channel.

## Scope

Please report issues involving memory safety, parser/decoder crashes, resource exhaustion, path handling, output overwrite, integrity verification, dependency compromise, or cryptographic misuse.

## Important limitations

- NARF/NEXUS is reversible preprocessing, not encryption or authentication.
- C1NX currently uses an unkeyed integrity digest; it does not authenticate a sender.
- C1AE has not received an independent cryptographic audit.
- Do not use this project as a security boundary or for production secrets.
