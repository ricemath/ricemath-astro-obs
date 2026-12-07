# Worker notes: ASTROOBS-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an npm package (package.json files/version/publishConfig), load() with no arg reads the packaged .wasm,
wasm/build-npm.sh builds and copies the .wasm and licence files (git-ignored), README, .github/workflows/npm.yml
(OIDC trusted publish, sha-pinned actions), and node test wasm/tests/package.mjs from an npm pack tarball.
