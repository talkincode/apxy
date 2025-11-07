# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.1] - 2025-11-07

### Added

- 🎯 **Target parameter shorthand support** - Now you can use simplified formats for local proxying:
  - Port only: `apxy -t 3000` instead of `apxy -t http://localhost:3000`
  - With colon: `apxy -t :3000`
  - Host:port: `apxy -t localhost:3000`
  - Full URLs still work: `apxy -t http://localhost:3000`
- 🔧 **Custom authentication parameter names** - Customize the URL parameter and header names for authentication:
  - `--auth-param` to set custom URL parameter name (default: `token`)
  - `--auth-header` to set custom header name (default: `X-Auth-Token`)
  - Example: `apxy -t 3000 -a secret --auth-param apikey --auth-header Authorization`

### Changed

- Improved startup output to show configured authentication parameter names when enabled
- Updated help text to reflect new options

### Fixed

- Better URL normalization for various input formats

## [0.1.0] - 2025-11-06

### Added

- Initial release
- Basic reverse proxy functionality
- Optional authentication via URL parameter or header
- Static binary compilation
- Cross-platform support (ARM64, AMD64)
