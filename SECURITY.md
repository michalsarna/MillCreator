# Security policy

## Supported version

Only the newest released version receives security fixes.

| Version | Supported |
|---------|-----------|
| v1.5.1 (latest) | yes |
| v1.5.0 | no, please update |
| v1.4.9 | no, please update |
| v1.4.8 | no, please update |
| v1.4.7 | no, please update |
| v1.4.6 | no, please update |
| v1.4.5 | no, please update |
| v1.4.4 | no, please update |
| v1.4.3 | no, please update |
| v1.4.2 | no, please update |
| v1.4.1 | no, please update |
| v1.4.0 | no, please update |
| v1.3.9 | no, please update |
| v1.3.8 | no, please update |
| v1.3.7 | no, please update |
| v1.3.6 | no, please update |
| v1.3.5 | no, please update |
| v1.3.4 | no, please update |
| v1.3.3 | no, please update |
| v1.3.2 | no, please update |
| v1.3.1 | no, please update |
| v1.3.0 | no, please update |
| v1.2.9 | no, please update |
| v1.2.8 | no, please update |
| v1.2.7 | no, please update |
| v1.2.6 | no, please update |
| v1.2.5 | no, please update |
| v1.2.4 | no, please update |
| v1.2.3 | no, please update |
| v1.2.2 | no, please update |
| v1.2.1 | no, please update |
| v1.2.0 | no, please update |
| v1.1.7 | no, please update |
| v1.1.6 | no, please update |
| v1.1.5 | no, please update |
| v1.1.4 | no, please update |
| v1.1.3 | no, please update |
| v1.1.2 | no, please update |
| v0.8.6 | no, please update |
| v0.8.5 | no, please update |
| v0.8.4 | no, please update |
| v0.8.3 | no, please update |
| v0.8.2 | no, please update |
| v0.8.1 | no, please update |
| v0.8.0 | no, please update |
| v0.7.0 | no, please update |
| v0.6.2 | no, please update |
| v0.6.1 | no, please update |
| v0.6.0 | no, please update |
| v0.5.9 | no, please update |
| v0.5.8 | no, please update |
| v0.5.7 | no, please update |
| v0.5.6 | no, please update |
| v0.5.5 | no, please update |
| v0.5.4 | no, please update |
| v0.5.3 | no, please update |
| v0.5.2 | no, please update |
| v0.5.1 | no, please update |
| v0.5.0 | no, please update |
| v0.4.2 | no, please update |
| v0.4.1 | no, please update |
| v0.4.0 | no, please update |
| v0.3.9 | no, please update |
| v0.3.8 | no, please update |
| v0.3.7 | no, please update |
| v0.3.6 | no, please update |
| v0.3.5 | no, please update |
| v0.3.4 | no, please update |
| v0.3.3 | no, please update |
| v0.3.2 | no, please update |
| v0.3.1 | no, please update |
| v0.3.0 | no, please update |
| v0.2.3 | no, please update |
| older | no, please update |

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's private vulnerability reporting:
<https://github.com/michalsarna/MillCreator/security/advisories/new>

Include the version, your operating system, what you did and what happened. Files that trigger the problem
(an SVG, PDF / Illustrator or image) are very helpful. You can expect an answer within a few days; a fix is released
as a new version.

## What counts

MillCreator opens files from other people (SVG, PDF / Illustrator, LightBurn, `.cre` projects, device and bit files) and
writes G-code for machines. Reports about crashes, hangs or memory use when opening a crafted file, and about anything
that could write unintended G-code, are in scope. Problems in the shared code are handled in
[baseCreator](https://github.com/michalsarna/baseCreator/security/advisories/new).

## Safety reminder

A milling machine is dangerous. MillCreator writes G-code and can stream it to a GRBL machine, and has been tested on a TwoTrees TTC450Pro, but not on other machines; test every job in the air
first, wear eye and ear protection and never leave a running machine unattended.
