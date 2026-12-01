# Security Policy

## Scope

Genesis is an **early research prototype**. It is not designed for production,
multi-tenant, or adversarial environments.

Do not connect it to:

- production systems or infrastructure;
- credentials, tokens, or private keys;
- untrusted code or untrusted users;
- networks without an explicit sandbox.

The current executor is a symbolic demo, not a real sandbox.

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Use GitHub's private security advisory:

<https://github.com/NJHTR/huggingwd/security/advisories/new>

Include:

- affected version/commit;
- reproduction steps;
- impact;
- suggested fix, if any.

We aim to acknowledge reports within 7 days and publish a fix or mitigation as
soon as practical. Since this is a research project, there is no bug bounty.

## Threat model (current)

- The daemon binds to `127.0.0.1` by default.
- There is no authentication; do not expose it publicly.
- The console is a local development tool.
- The symbolic executor has no filesystem/network access.
- Future tools must be added behind a permission layer and a real sandbox.

## Known limitations

- No sandboxed code execution yet.
- No authentication/authorization.
- No audit log integrity guarantees.
- No protection against prompt/teaching poisoning; verification is the current
  defense.
