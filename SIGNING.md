# Code signing policy

MyPdf v0.24.0 is unsigned. The SHA-256 checksum in the [release notes](https://github.com/Ceyit-Amine/MyPdf/releases/tag/v0.24.0) identifies the published installer. It does not verify publisher identity.

## Proposed signing process

MyPdf is seeking free code signing from [SignPath.io](https://signpath.io) with a certificate issued to [SignPath Foundation](https://signpath.org). Signing is disabled by default. No approval or endorsement is implied.

[Ceyit-Amine](https://github.com/Ceyit-Amine) maintains the project and is the author, reviewer of external contributions and designated signing approver. Contributors with signing or repository write access must use MFA. The maintainer must review changes to the pinned PdfCraft revision, patch, dependencies, build scripts and workflow before requesting a signature. Each signing request requires manual approval.

The [Windows workflow](.github/workflows/windows.yml) builds MyPdf from the main branch, using the pinned upstream source and the MyPdf changes. It accepts no external binary input. When signing is enabled, the workflow checks the executable signature before packaging and the installer signature before staging a release. Publication is a separate manual step.

## Privacy

Opening, reading and searching local PDFs use local processing. Recent files, favorites, settings and recovery data may be stored on this PC. MyPdf disables automatic app update checks. Opening an external link or using a network service can send information to the destination under that service’s privacy policy. Review the destination before sending document content. The signing workflow handles release builds and does not need readers’ documents.

## Maintainer setup after approval

1. Confirm with the Foundation that the pinned upstream and patch arrangement is accepted. Enable MFA, connect the approved repository and restrict the signing policy to this workflow on `main` with manual approval.
2. Configure two GitHub artifact archives in SignPath, each with exactly one file, `MyPdf.exe` or `MyPdf-Setup.msi`. Require product name `MyPdf`, the reviewed release version and timestamped production signatures.
3. Set GitHub Actions variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT`, `SIGNPATH_POLICY`, `SIGNPATH_EXE_CONFIG` and `SIGNPATH_MSI_CONFIG` to the assigned ID and slugs. Store a submit-only token in the Actions secret `SIGNPATH_API_TOKEN`. Never commit credentials.
4. Run **Windows installer** from the reviewed main commit with signing selected. Check each request in SignPath before approval. Test the verified MSI, publish it with its matching checksum and update the signing status on the download page.
