# Standalone web SDK archives

These are the unmodified npm archives from the standalone SDK's
`distribution/` directory. `provenance.json` records their originating commit
and SHA-256 checksums. Each package includes its license. Update the archives,
provenance, Bun lockfile, generated host resources, scaffold pins and catalog
pins together when adopting a new SDK revision.

Keep the exact archives in the application source tree so a release checkout
does not need the SDK repository to serve them again. This is not a mirror
of the NPM registry or of other transitive dependencies.
