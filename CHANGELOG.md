# Changelog

## [0.21.3](https://github.com/seuros/upkg/compare/upkg-v0.21.2...upkg-v0.21.3) (2026-12-28)


### Bug Fixes

* avoid GitHub API release lookup in the installer ([#42](https://github.com/seuros/upkg/issues/42)) ([da4b19a](https://github.com/seuros/upkg/commit/da4b19ad77f40ef2e17100f68999e400d4e70e43))

## [0.21.2](https://github.com/seuros/upkg/compare/upkg-v0.21.1...upkg-v0.21.2) (2026-12-07)


### Bug Fixes

* **http:** gate header helper to macOS, its only callers ([689bf45](https://github.com/seuros/upkg/commit/689bf45755f7aee9f21c17833b37e8d494767798))

## [0.21.1](https://github.com/seuros/upkg/compare/upkg-v0.21.0...upkg-v0.21.1) (2026-11-27)


### Bug Fixes

* **install:** apply Homebrew symlink post-install steps, report skipped ones ([5fb4d75](https://github.com/seuros/upkg/commit/5fb4d753edf1a8c5b50e7fb177b38de8c19f6a37))
* **install:** run ca-certificates' bundle builder, the one trusted script ([dc9c384](https://github.com/seuros/upkg/commit/dc9c38427961444c807b7be61a646307e364f21f))

## [0.21.0](https://github.com/seuros/upkg/compare/upkg-v0.20.0...upkg-v0.21.0) (2026-11-09)


### ⚠ BREAKING CHANGES

* **host:** Runner no longer has exists, read_to_string, modified or read_dir; implement Filesystem and return it from Runner::filesystem() instead. A runner that relied on the defaults for is_root/has_command (the host's euid and PATH) must now implement them, or pass an explicit Privilege.
* **manifest:** manifest::Error is #[non_exhaustive] and has a Refused variant; parse error messages changed wording (unknown key, missing key, `packages[i]` ...) and no longer quote the file.

### Features

* **host:** a Runner lends files only when it says so ([09cd672](https://github.com/seuros/upkg/commit/09cd672b8bb1aa8218c1ab0894646bdbe7011c5c))
* **host:** Host::status and Host::missing, which upkg check now runs ([e925e69](https://github.com/seuros/upkg/commit/e925e69ebcab75cf64c0a8c2468e0098693d4ee4))
* **manifest:** safe loader for untrusted checkouts, requested names, digest ([a6e5122](https://github.com/seuros/upkg/commit/a6e51226959e1ec6729a6e99fb87ddb440356a7a))


### Bug Fixes

* **cli:** read ./upkg.toml as an untrusted file ([a6351f6](https://github.com/seuros/upkg/commit/a6351f6f9c98bf4377267efa938f742b12fe5a44))

## [0.20.0](https://github.com/seuros/upkg/compare/upkg-v0.19.0...upkg-v0.20.0) (2026-11-09)


### Features

* **catalog:** alias protoc, pkg-config and sqlite headers; macOS resolves too ([6225015](https://github.com/seuros/upkg/commit/6225015bb9e2c7429a6502fed131ad6c6976ef1e))
* **cli:** install and check read ./upkg.toml when no packages are named ([091bd1c](https://github.com/seuros/upkg/commit/091bd1c8199c67cd4862f77116e2439369f5bac4))
* **manifest:** read upkg.toml, resolve it per backend, install it as root ([b4d32d3](https://github.com/seuros/upkg/commit/b4d32d30a607243602611979b71f0b9433d389a8))

## [0.19.0](https://github.com/seuros/upkg/compare/upkg-v0.18.0...upkg-v0.19.0) (2026-11-08)


### Features

* **cli:** add refresh, upgrade --full, cleanup and reboot-required ([2cc5c7a](https://github.com/seuros/upkg/commit/2cc5c7adcde944aa5fbb0554ec21d144357bf879))
* **host:** add a host-maintenance library ([2a7a401](https://github.com/seuros/upkg/commit/2a7a401a638c738730a14de06c862437245316c3))


### Bug Fixes

* **linux:** detect distros from quoted os-release values ([ad5e017](https://github.com/seuros/upkg/commit/ad5e0176580d9a7b43330aab0c9f1768202d1e5a))

## [0.18.0](https://github.com/seuros/upkg/compare/upkg-v0.17.2...upkg-v0.18.0) (2026-11-08)


### Features

* **build:** add native bash source build ([2b544d8](https://github.com/seuros/upkg/commit/2b544d876e41410eb66b2e013585271def1abba6))
* **build:** add native coreutils source build ([89160ab](https://github.com/seuros/upkg/commit/89160abf6b7c07bd06386e4888cbd9763dfb848b))


### Bug Fixes

* **build:** drop coreutils leftovers from the shared recipe move ([41ad467](https://github.com/seuros/upkg/commit/41ad46720687096ea72b1bf697d21aa95afe7db1))
* **build:** fail closed on unsupported source formulas ([30b3ae7](https://github.com/seuros/upkg/commit/30b3ae771530201e7d3baa5336527a164e08ce0f))

## [0.17.2](https://github.com/seuros/upkg/compare/upkg-v0.17.1...upkg-v0.17.2) (2026-10-29)


### Bug Fixes

* **brew:** accept prefix-template post-install paths without a base ([e869725](https://github.com/seuros/upkg/commit/e86972541938e0a2ab2c17525b8e363838513454))

## [0.17.1](https://github.com/seuros/upkg/compare/upkg-v0.17.0...upkg-v0.17.1) (2026-10-29)


### Bug Fixes

* **brew:** reject bottles built for newer macOS releases ([6db8059](https://github.com/seuros/upkg/commit/6db80595f8305c8cd125b7a708e9b21ac1ce135c))

## [0.17.0](https://github.com/seuros/upkg/compare/upkg-v0.16.1...upkg-v0.17.0) (2026-10-23)


### Features

* add upkg check command ([acc3afc](https://github.com/seuros/upkg/commit/acc3afcdb84ea1ab647faa34a22bacbec94d08c9))


### Bug Fixes

* **ci:** gate dead code that only one target ever reaches ([27f5a12](https://github.com/seuros/upkg/commit/27f5a1291d8eec016278e802944144a1c5277521))

## [0.16.1](https://github.com/seuros/upkg/compare/upkg-v0.16.0...upkg-v0.16.1) (2026-10-16)


### Bug Fixes

* **release:** build FreeBSD binary natively in a 15.1 VM ([3af3a79](https://github.com/seuros/upkg/commit/3af3a79b0ed6393120db9e8c647017bf0b1e8a68))

## [0.16.0](https://github.com/seuros/upkg/compare/upkg-v0.15.0...upkg-v0.16.0) (2026-10-15)


### Features

* **install:** apply Homebrew declarative post-install links ([#31](https://github.com/seuros/upkg/issues/31)) ([afa6ca4](https://github.com/seuros/upkg/commit/afa6ca4257da3e37a137810654ba4f992f108918))


### Bug Fixes

* **install:** read tag_name from single-line release JSON ([4cd3dee](https://github.com/seuros/upkg/commit/4cd3dee01ad55c77388063db6ca08e6986de5ef7))

## [0.15.0](https://github.com/seuros/upkg/compare/upkg-v0.14.0...upkg-v0.15.0) (2026-10-06)


### Features

* **backend:** apk backend, run as root or via doas, apt update on fresh images ([8bc3711](https://github.com/seuros/upkg/commit/8bc3711e4a3a01394e95c380084e9522cdfb65f9))
* **release:** aarch64-musl and FreeBSD binaries; install.sh FreeBSD, wget/fetch, doas ([3b1a53c](https://github.com/seuros/upkg/commit/3b1a53cf881e88c7d96acc585c416bad089d4b3e))

## [0.14.0](https://github.com/seuros/upkg/compare/upkg-v0.13.0...upkg-v0.14.0) (2026-09-26)


### Features

* add reinstall command ([113236c](https://github.com/seuros/upkg/commit/113236c547857b2bf503d340a24bcf53a9d63b1b))
* adopt usage-rs completions and embedded outcome, trim dependency features ([5563458](https://github.com/seuros/upkg/commit/556345812e40cb77af61f1e806eced5bcc0103ee))


### Bug Fixes

* **android:** add missing list_spec ([36bd78c](https://github.com/seuros/upkg/commit/36bd78c8b1c82c7c4a7b8738abbf1606c65a753c))
* **build:** refuse unsupported formulas before touching the cellar ([a0a90e1](https://github.com/seuros/upkg/commit/a0a90e11da642f761826dcfb047f1c632d53f170))
* **cellar:** don't treat empty kegs or store entries as installed ([6a25ff4](https://github.com/seuros/upkg/commit/6a25ff455d23db4d8f918edeae760c152d650b4b))
* **install:** keep installed dependencies that cannot be upgraded ([ac2844f](https://github.com/seuros/upkg/commit/ac2844f231d42cb4dc93c73ba1a56f06e17fb6bc))
* **patch:** only rewrite version segments in Cellar paths ([fa62cc4](https://github.com/seuros/upkg/commit/fa62cc4885b1a79408d41de105003b667ee622b6))

## [0.13.0](https://github.com/seuros/upkg/compare/upkg-v0.12.1...upkg-v0.13.0) (2026-09-05)


### Features

* migrate CLI to usage-rs ([aae4d89](https://github.com/seuros/upkg/commit/aae4d899119e3be316d47b3021a7a8a19552b549))

## [0.12.1](https://github.com/seuros/upkg/compare/upkg-v0.12.0...upkg-v0.12.1) (2026-09-05)


### Bug Fixes

* drop regex dep and bundled sqlite to shrink binary 9.3M -&gt; 6.5M ([aae8656](https://github.com/seuros/upkg/commit/aae8656b870254ef5be9abdc2d85bfb3c821141e))

## [0.12.0](https://github.com/seuros/upkg/compare/upkg-v0.11.2...upkg-v0.12.0) (2026-08-30)


### Features

* show version in help banner ([035d151](https://github.com/seuros/upkg/commit/035d151e73adf3f7db13de01a189cd0da227dcce))
* support Docker Desktop cask artifacts ([40f48fe](https://github.com/seuros/upkg/commit/40f48fecf637107e04cce869b55f3eca6666d37f))


### Bug Fixes

* fix build ([6e03776](https://github.com/seuros/upkg/commit/6e037768bd8605b03cc66404b143aa97fc11e15d))

## [0.11.2](https://github.com/seuros/upkg/compare/upkg-v0.11.1...upkg-v0.11.2) (2026-07-06)


### Bug Fixes

* **ci:** bump pinned rust-toolchain to 1.96.1 for rama 0.3.0-rc.1 MSRV ([b3b33dd](https://github.com/seuros/upkg/commit/b3b33dd1ea993db36a5da6b42ea89669d971deb3))

## [0.11.1](https://github.com/seuros/upkg/compare/upkg-v0.11.0...upkg-v0.11.1) (2026-07-06)


### Bug Fixes

* dedupe identical if/else-if arms in cask delete escalation ([d6b419a](https://github.com/seuros/upkg/commit/d6b419aec50989570754d1c03e784be416fb878e))

## [0.11.0](https://github.com/seuros/upkg/compare/upkg-v0.10.0...upkg-v0.11.0) (2026-06-26)


### Features

* divergent-name alias catalog ([cc2fa52](https://github.com/seuros/upkg/commit/cc2fa52f6e7b3b71b12817fa7b3316899f08fee2))

## [0.10.0](https://github.com/seuros/upkg/compare/upkg-v0.9.1...upkg-v0.10.0) (2026-06-13)


### Features

* add installer PATH setup ([ff38a0e](https://github.com/seuros/upkg/commit/ff38a0e4c88959a26d82a070436e9874994241f5))
* add upkg shaman health check ([1454bdc](https://github.com/seuros/upkg/commit/1454bdc909c8fb520f6eab596aff6a36aa659b68))
* **cask:** support pkg artifacts ([d2b6761](https://github.com/seuros/upkg/commit/d2b67610bbf0cae568254b8b4173446c07b077a5))


### Bug Fixes

* **cask:** detect dmg blobs without file extension ([f0991d9](https://github.com/seuros/upkg/commit/f0991d9189f42a22c676f6a1b65d1af40627cd11))

## [0.9.1](https://github.com/seuros/upkg/compare/upkg-v0.9.0...upkg-v0.9.1) (2026-05-28)


### Bug Fixes

* derive Debug on CommandSpec for test expect_err ([51ffb68](https://github.com/seuros/upkg/commit/51ffb6812f67f9f55786ab9bb44aa9022362175b))

## [0.9.0](https://github.com/seuros/upkg/compare/upkg-v0.8.1...upkg-v0.9.0) (2026-05-28)


### Features

* **search:** add `upkg search` command across all backends ([7a553fa](https://github.com/seuros/upkg/commit/7a553fa2295ad57a5decb97eb5216aa8e9032e72))

## [0.8.1](https://github.com/seuros/upkg/compare/upkg-v0.8.0...upkg-v0.8.1) (2026-05-27)


### Bug Fixes

* handle flat binary/app artifact shape in cask parser ([f29f004](https://github.com/seuros/upkg/commit/f29f004fcef553d3850e4f684e807c3f7364fea5))

## [0.8.0](https://github.com/seuros/upkg/compare/upkg-v0.7.2...upkg-v0.8.0) (2026-05-27)


### Features

* add CI test and manual integration workflows ([4a3a3f5](https://github.com/seuros/upkg/commit/4a3a3f54ad34b38315c79f0f4d696c8569904961))


### Bug Fixes

* pin CI toolchain to MSRV 1.95 ([686d7d4](https://github.com/seuros/upkg/commit/686d7d45476edab80018dd96404dd3a8dc3ae783))
* update all dependencies to latest compatible versions ([f15a00d](https://github.com/seuros/upkg/commit/f15a00d4f9d14eb6ba4a5517326282d2c8e11519))
* use convert for Linux imagemagick verify, dry-run --app on macOS ([42bae12](https://github.com/seuros/upkg/commit/42bae12d327301580c4eb4da1244ed0b2ad11c0b))
* use imagemagick for integration tests, add macOS --app test ([#17](https://github.com/seuros/upkg/issues/17)) ([4587962](https://github.com/seuros/upkg/commit/4587962d9abc3692c47bd1095f13644478f05e3d))

## [0.7.2](https://github.com/seuros/upkg/compare/upkg-v0.7.1...upkg-v0.7.2) (2026-05-24)


### Bug Fixes

* add cfg gates to silence dead_code warnings on Linux ([21dd6ca](https://github.com/seuros/upkg/commit/21dd6cab03d3deae6a6bda8cb66e1be457a1c010))

## [0.7.1](https://github.com/seuros/upkg/compare/upkg-v0.7.0...upkg-v0.7.1) (2026-05-24)


### Bug Fixes

* add missing list_spec for FreeBSD backend ([dfd27cc](https://github.com/seuros/upkg/commit/dfd27ccaa055f45aab288bd2e5e9a64d738c2eb8))

## [0.7.0](https://github.com/seuros/upkg/compare/upkg-v0.6.0...upkg-v0.7.0) (2026-05-24)


### Features

* add list command support for Windows backend ([10b7547](https://github.com/seuros/upkg/commit/10b75472ee801db3799138ce0359358141d15bc4))

## [0.6.0](https://github.com/seuros/upkg/compare/upkg-v0.5.4...upkg-v0.6.0) (2026-05-24)


### Features

* add list command support for Linux and Ravenports backends ([d3b2d0f](https://github.com/seuros/upkg/commit/d3b2d0f0a1b44a59dfe959dbbc5136b9e6165965))
* add list command support for Linux and Ravenports backends ([63e1b32](https://github.com/seuros/upkg/commit/63e1b32c95135c019879f97e1cde2bad220a0dfd))


### Bug Fixes

* harden install flow with retry, locking, privilege escalation, and Mach-O patching ([fb0660e](https://github.com/seuros/upkg/commit/fb0660e2f3591d9b6efad2d1f24f32e45039c1b7))

## [0.5.4](https://github.com/seuros/upkg/compare/upkg-v0.5.3...upkg-v0.5.4) (2026-05-24)


### Bug Fixes

* patch @@HOMEBREW_PREFIX@@ placeholders in Mach-O binaries without install_name_tool ([912488b](https://github.com/seuros/upkg/commit/912488b06adce6a86db1ae02b0c8280ead597fb9))
* resolve relative symlink targets before recursive linking ([0a5baa6](https://github.com/seuros/upkg/commit/0a5baa61acc8b3adf302a92b7f0220d1a93f9c3b))

## [0.5.3](https://github.com/seuros/upkg/compare/upkg-v0.5.2...upkg-v0.5.3) (2026-05-24)


### Bug Fixes

* fall back to closest newer bottle when no same-or-older bottle exists ([cdf3926](https://github.com/seuros/upkg/commit/cdf392637648b241d70c61353463352178d5aa7d))

## [0.5.2](https://github.com/seuros/upkg/compare/upkg-v0.5.1...upkg-v0.5.2) (2026-05-23)


### Bug Fixes

* use max_attempts field instead of builder method call ([8230ca5](https://github.com/seuros/upkg/commit/8230ca59beebe6e9e24ce08f5d39c475825b9203))

## [0.5.1](https://github.com/seuros/upkg/compare/upkg-v0.5.0...upkg-v0.5.1) (2026-05-23)


### Bug Fixes

* add cfg gates to Ravenports backend to eliminate dead_code warnings ([9fda467](https://github.com/seuros/upkg/commit/9fda46719140e3389b310b071a5dab9c2406249d))
* retry API formula fetches with exponential backoff and jitter ([d59c69f](https://github.com/seuros/upkg/commit/d59c69ff4694465f2d2818c4b834025ac758ac2e))

## [0.5.0](https://github.com/seuros/upkg/compare/upkg-v0.4.0...upkg-v0.5.0) (2026-05-23)


### Features

* add Ravenports and DragonFlyBSD backend support ([ea422c7](https://github.com/seuros/upkg/commit/ea422c744dd9970c4e7ac4490172c83b177eaa6c))
* auto-detect app casks ([b222332](https://github.com/seuros/upkg/commit/b222332c8a860d104115c0a7cf5d62b732e29dc7))
* **list:** add installed package state db ([ce22e45](https://github.com/seuros/upkg/commit/ce22e4552462bb09644d53771a48d218ece8fc80))


### Bug Fixes

* **linker:** replace same-formula links on upgrade ([9584529](https://github.com/seuros/upkg/commit/958452938618704c5917a30a46bbad849dab5309))

## [0.4.0](https://github.com/seuros/upkg/compare/upkg-v0.3.0...upkg-v0.4.0) (2026-05-02)


### Features

* add self-upgrade command ([018aac8](https://github.com/seuros/upkg/commit/018aac8d50932d66e4c1b7193926f4d450355c16))

## [0.3.0](https://github.com/seuros/upkg/compare/upkg-v0.2.1...upkg-v0.3.0) (2026-05-02)


### Features

* add cask app installs ([1ffc2f3](https://github.com/seuros/upkg/commit/1ffc2f3b3ba7016799c7f2cc572384bc3dea33a1))
* add version flag ([a2ea5ec](https://github.com/seuros/upkg/commit/a2ea5ecc46b851884d7eb3f600e91293ddcbee6a))

## [0.2.1](https://github.com/seuros/upkg/compare/upkg-v0.2.0...upkg-v0.2.1) (2026-05-02)


### Bug Fixes

* statically link xz support ([359f3f5](https://github.com/seuros/upkg/commit/359f3f521424050231668dca9fd9f011149dc3d4))

## [0.2.0](https://github.com/seuros/upkg/compare/upkg-v0.1.0...upkg-v0.2.0) (2026-05-02)


### Features

* add Linux ARM64 release artifact ([daf709a](https://github.com/seuros/upkg/commit/daf709a0761356c4d2eb96fdd56a762b5997eb64))
