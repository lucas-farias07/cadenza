# .NET versions

Checked 2026-12-18.

- **Support dates:** .NET 8 and .NET 9 both reached end of support on 2026-11-10 (Microsoft extended STS to 24 months); .NET 10 (LTS) is supported until 2028-11-14. Source: https://devblogs.microsoft.com/dotnet/dotnet-8-9-end-of-support/ and https://learn.microsoft.com/dotnet/core/releases-and-support.
- **What Cadenza targets:** .NET 10 first. net8.0 and net9.0 projects are best effort, since Microsoft no longer supports them.
- **Tried (SDK 10.0.404, `dotnet msbuild -getProperty/-getItem` and `dotnet build`):** single-target net8.0, single-target net9.0 and a net8.0;net10.0 multi-target project all evaluate, list their files and build with no errors. A multi-target fixture is in `crates/cadenza-core/tests/fixtures`.
- **Not tried:** running net8/net9 programs (this machine has only the 10.0 runtime), debugging them (M6), and the language server on them (M3).
