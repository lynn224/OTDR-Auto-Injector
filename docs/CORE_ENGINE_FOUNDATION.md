# OTDR Core Engine Foundation

This patch introduces deterministic identity/wavelength resolution and the historical FAT grid coordinate profile.

## Safety boundaries
- Conflicting or missing identity/wavelength returns `Review`.
- `parse_sor` and `inject_workbook` intentionally return `NotImplemented`.
- No synthetic OTDR measurement is generated.
- These tests do not establish compatibility with genuine vendor SOR files.

## Next implementation gates
1. Native SOR decoder tested against genuine vendor SOR fixtures.
2. Event Table XLSX reader and cross-validation.
3. Template scanner and profile discovery.
4. XLSX injection with formatting/feature-preservation checks.
5. End-to-end regression against a known-correct workbook.
