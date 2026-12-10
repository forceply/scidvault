# First registry publication (preparation only)

ScidVault is not yet eligible for registry publication. The existing
manifest deliberately sets publish=false and still has development
dependencies. These are not removed by the new release workflow.

The first publication uses the existing Cargo registry authentication,
not Trusted Publishing. The new registry-release.yml is a prepared
workflow for the future fully qualified release. It checks exact native
qualification runs, registry-only dependencies, six platform archives
and minimum Rust. Publication is only from the exact matching tag and
requires all checks to pass. It verifies the reproduced archive and
published registry bytes before creating a GitHub release.

This workflow does not establish the final v0.1 acceptance verdict or
replace the independent review, downstream identity checks and native
semantic/resource/performance qualification already required by the
release dossier. No required manual deployment reviewers are intended
under the owner's policy. Do not enable the development manifest until
the final dependency and native acceptance work is complete.
