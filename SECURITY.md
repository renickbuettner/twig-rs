# Security Policy

## Supported versions

Security reports are welcome for the current `main` branch and current `0.x` releases. Older releases are not guaranteed to receive fixes; upgrade to a supported version where possible.

## Report privately

Please do not report vulnerabilities in public issues. Send details to [complains@renick.io](mailto:complains@renick.io) or use [GitHub Security Advisories](https://github.com/renickbuettner/twig-rs/security/advisories/new). Include the affected version, impact, and a minimal reproduction when practical. Keep exploit details private until a fix or coordinated disclosure is ready.

## Threat model

Templates are trusted by default. Do not render attacker-controlled templates in an unrestricted `Environment`: templates may use the filters, functions, methods, properties, and extensions made available by the host. For untrusted templates, use a restrictive `SecurityPolicy` with `Sandbox` or sandboxed rendering, and expose only trusted host integrations.

The template sandbox is an application-level capability policy, not an operating-system or process isolation boundary. It cannot constrain side effects or resource use inside host-provided extensions, objects, or callbacks. Keep those integrations trusted and isolate the process separately when stronger containment is required.

## Resource limits

Configure `twig_rs::env::Limits` on each `Environment` with `set_limits` when rendering untrusted input. Limits cover parser nesting, render steps, output bytes, `range()` elements, and array-literal value depth. The default nesting and range limits are finite, but `max_steps` and `max_output_bytes` default to unlimited; set application-appropriate budgets explicitly.

These limits are not a general CPU or memory quota and do not bound host callbacks. The `matches` operator runs on a backtracking matcher whose work is bounded by `Limits::max_regex_backtracks` (default 1,000,000 steps, PHP's `pcre.backtrack_limit`). A host can lower it; an inline `(*LIMIT_MATCH=n)` can lower it further but not raise it. Lower it for adversarial input instead of assuming the other render budgets act as a timeout for regular-expression work.
