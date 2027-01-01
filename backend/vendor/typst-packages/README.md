# Vendored Typst packages

Source: https://github.com/typst/packages (`packages/preview/<name>/<version>`), images removed.
Loaded at runtime from here (override with env `TYPST_PACKAGE_PATH`); no network access.

Packages: ibanator 0.1.0, rustycure 0.2.0, sepay 0.1.1 (all used for the EPC QR code).
Keep each package's LICENSE. Dependabot cannot see these packages: `backend/tools/update_typst_packages.py` (workflow `typst-packages.yml`, weekly) compares them with typst/packages and updates the files, the imports in our templates and this list, including all transitive `@preview/...` imports.
