# Security Policy

## Supported versions

This project is pre-1.0. Only the latest commit on `main` receives security fixes.

## Reporting a vulnerability

**Please do not open a public issue or pull request for a security problem.**

Report it privately through GitHub's "Report a vulnerability" button on the repository's **Security** tab
(private vulnerability reporting). If that isn't available, contact the maintainer directly through the
email on their GitHub profile.

Include:

- a description of the issue and its impact;
- steps to reproduce, or a proof of concept;
- the commit or version you tested.

You can expect an acknowledgement within a few business days. We will agree on a fix and disclosure timeline with
you, and credit you in the release notes unless you prefer otherwise.

## Scope

In scope: the code in this repository, including authentication, password handling, tenancy isolation, and the
default configuration.

Out of scope: vulnerabilities in your own application built on top of this framework, and issues in third-party
dependencies that are better reported upstream (we will still update dependencies when a fix is available).
