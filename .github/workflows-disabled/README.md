# Disabled workflows

These workflows come from upstream LoopCraft. They run on a schedule or on release, and need
signing certificates, service tokens or settings that only the original project has (Apple and
Azure signing, SonarCloud, ArtCraft services, the nightly launcher).

They are parked here so they don't fail every night on this repository. To turn one back on,
add the secrets it uses under Settings › Secrets and variables › Actions, check its
`github.repository` guards, and move it back to `.github/workflows/`.
