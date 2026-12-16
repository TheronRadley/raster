# Release checklist

This is a checklist, not a claim that any release is signed or production-ready.
Release creation, signing, publishing and changes to repository settings require
maintainer authorization.

1. Review [limitations](LIMITATIONS.md), the [platform matrix](PLATFORMS.md)
   and open security issues. Record the exact commit and unresolved risks.
2. Run formatting, strict Clippy, tests, release builds and the relevant PTY,
   installer and documentation checks from [CONTRIBUTING.md](../CONTRIBUTING.md).
   Check the Rust 1.88 MSRV and stable CI results for the release commit.
3. Validate installation, editing, saving, terminal restoration, upgrades and
   uninstall on the actual target platforms. CI alone is not Windows 10/11 or
   Termux device validation. Record environments and outcomes.
4. Review bundled licenses and notices, version and release notes. Do not mark
   unfinished behavior as supported.
5. If authorized and available, sign release artifacts and publish checksums
   from the actual generated files. Document how to verify them. Never claim a
   signature or checksum exists before checking it.
6. Publish the approved tag and artifacts, verify downloads and update links.
   Clearly label unsigned previews and avoid replacing a working link with an
   unvalidated artifact.
