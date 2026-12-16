# Changelog

## [0.8.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.7.0...v0.8.0) (2026-12-15)


### Features

* Set a queue's receive message wait time from its config ([#26](https://github.com/TechnologyAdvice/pinnothera/issues/26)) ([8b971d4](https://github.com/TechnologyAdvice/pinnothera/commit/8b971d494598e82ab6c8e4a1b45328e24b85629a))

## [0.7.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.6.1...v0.7.0) (2026-11-24)


### Features

* Set a queue's visibility timeout from its config ([#24](https://github.com/TechnologyAdvice/pinnothera/issues/24)) ([48efa46](https://github.com/TechnologyAdvice/pinnothera/commit/48efa4630fb60d7a84cef7a3f10aa7a0889531a0))

## [0.6.1](https://github.com/TechnologyAdvice/pinnothera/compare/v0.6.0...v0.6.1) (2026-03-28)


### Bug Fixes

* rename CI workflow to release and update Docker build command format ([3a15b90](https://github.com/TechnologyAdvice/pinnothera/commit/3a15b906fbdf50f31d6627b4975bad9b605ad860))

## [0.6.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.5.0...v0.6.0) (2026-03-28)


### Features

* Add support for multi-platform Docker builds ([18641bf](https://github.com/TechnologyAdvice/pinnothera/commit/18641bfbf0fd7484103089bbc3fd6fbe77de7bda))

## [0.5.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.4.0...v0.5.0) (2026-02-11)


### Features

* capture errors from get queue url request ([#18](https://github.com/TechnologyAdvice/pinnothera/issues/18)) ([d50f09b](https://github.com/TechnologyAdvice/pinnothera/commit/d50f09bed9126abbf4d81c6af30667bb5f8be0e6))

## [0.4.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.3.3...v0.4.0) (2026-02-10)


### Features

* Add queue creation error log ([#16](https://github.com/TechnologyAdvice/pinnothera/issues/16)) ([c408a83](https://github.com/TechnologyAdvice/pinnothera/commit/c408a8396461587e3dcce9221cbf8d690318a58e))

## [0.3.3](https://github.com/TechnologyAdvice/pinnothera/compare/v0.3.2...v0.3.3) (2026-02-10)


### Bug Fixes

* setup fifo with high throughput mode and sync attributes between topic and queue ([#9](https://github.com/TechnologyAdvice/pinnothera/issues/9)) ([a613e55](https://github.com/TechnologyAdvice/pinnothera/commit/a613e55712eb62d5980c2a1bbd91df3a4b3e6a05))

## [0.3.2](https://github.com/TechnologyAdvice/pinnothera/compare/v0.3.1...v0.3.2) (2026-02-10)


### Bug Fixes

* ensure queue name is a string for configuration application ([73b54b8](https://github.com/TechnologyAdvice/pinnothera/commit/73b54b8efdead862089e08894c5def78177c99b4))

## [0.3.1](https://github.com/TechnologyAdvice/pinnothera/compare/v0.3.0...v0.3.1) (2026-02-10)


### Bug Fixes

* enhance logging for queue configuration application ([ba05132](https://github.com/TechnologyAdvice/pinnothera/commit/ba05132838fed3bf57ddc4e4804a2bf812c0d429))

## [0.3.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.2.2...v0.3.0) (2026-02-10)


### Features

* Improve logging and error handling and docs ([#10](https://github.com/TechnologyAdvice/pinnothera/issues/10)) ([a73d025](https://github.com/TechnologyAdvice/pinnothera/commit/a73d025b3165c97c253eb85c370e787d14cdb83f))

## [0.2.2](https://github.com/TechnologyAdvice/pinnothera/compare/v0.2.1...v0.2.2) (2026-02-06)


### Bug Fixes

* remove rust:nightly reinstall that was breaking docker image build ([#7](https://github.com/TechnologyAdvice/pinnothera/issues/7)) ([9ac4304](https://github.com/TechnologyAdvice/pinnothera/commit/9ac4304b7af3d1f2c068a5528a4a1eac3e192a07))

## [0.2.1](https://github.com/TechnologyAdvice/pinnothera/compare/v0.2.0...v0.2.1) (2026-02-06)


### Bug Fixes

* corrects Dockerfile --from target ([#5](https://github.com/TechnologyAdvice/pinnothera/issues/5)) ([15ec428](https://github.com/TechnologyAdvice/pinnothera/commit/15ec4286bb32e7b74a74807e47fbea7d939e2b7f))

## [0.2.0](https://github.com/TechnologyAdvice/pinnothera/compare/v0.1.1...v0.2.0) (2026-02-05)


### Features

* add support for fifo topics/queues ([#4](https://github.com/TechnologyAdvice/pinnothera/issues/4)) ([fcc2d08](https://github.com/TechnologyAdvice/pinnothera/commit/fcc2d08e4fb3c0872dfe9a7904f7bf57e12b5f86))


### Bug Fixes

* release ([77ad6c1](https://github.com/TechnologyAdvice/pinnothera/commit/77ad6c1cde8a6f584ee327452afe8278d27bffc9))

## [0.1.1](https://github.com/TechnologyAdvice/pinnothera/compare/v0.1.0...v0.1.1) (2024-03-28)


### Bug Fixes

* platform -&gt; platforms ([9f2a57a](https://github.com/TechnologyAdvice/pinnothera/commit/9f2a57a016935125580b34b759066feeca1c5a91))

## 0.1.0 (2024-03-28)


### Features

* Add 'force-success' flag as CLI argument ([2254fa7](https://github.com/TechnologyAdvice/pinnothera/commit/2254fa76bd594789407146392fc1880a00ad473e))
* Add 'QE' as recognized environment identifier ([1e2fb2a](https://github.com/TechnologyAdvice/pinnothera/commit/1e2fb2a2115f85c14edf338e7a6cfff71b32a8d0))
* Add `test` as a valid environment identifier ([474b14d](https://github.com/TechnologyAdvice/pinnothera/commit/474b14db70ae3684910aebd4700ebf11f47fb335))
* add access policy ([5c795e0](https://github.com/TechnologyAdvice/pinnothera/commit/5c795e0314cc3c1beb72fecd3de62dfd870ddca4))
* add build step ([53f6ef5](https://github.com/TechnologyAdvice/pinnothera/commit/53f6ef5d54199868b9ef2e4a8c1e0c6926b2ea4e))
* Fail if no access policy can be assembled and the environment is non-local ([2365e2f](https://github.com/TechnologyAdvice/pinnothera/commit/2365e2ff6270d29656cff3886ed62ea080727a02))
* Implement automatic AWS account ID resolution ([99d2b68](https://github.com/TechnologyAdvice/pinnothera/commit/99d2b6825e1d2a3db4c7deb31c8f12c5c3f14af5))
* Implement automatic AWS account ID resolution ([1c3e837](https://github.com/TechnologyAdvice/pinnothera/commit/1c3e837a65034992f57cb35a14887d560fa2e1be))
* Implement queue policy creation ([7bb9d61](https://github.com/TechnologyAdvice/pinnothera/commit/7bb9d61217ac6d613b0211452981bc79639e6ad5))
* Initial implementation of command line argument support ([2a9d4d1](https://github.com/TechnologyAdvice/pinnothera/commit/2a9d4d18c3de9eecb6af154b7f8eb7d6ea7b20b4))
* MVP implementation of command line argument support ([45c91dd](https://github.com/TechnologyAdvice/pinnothera/commit/45c91dd74ece373b389108167f6035eeba538749))
* Proper exit codes ([d1f136a](https://github.com/TechnologyAdvice/pinnothera/commit/d1f136a347b5e7f5e87deec54501978da339cce1))


### Bug Fixes

* Fix binary naming scheme ([4f3077e](https://github.com/TechnologyAdvice/pinnothera/commit/4f3077e5405975130584f3ad93323929b3e252f0))
* Fix enum variant when constructing EnvName::QE ([da3a7e5](https://github.com/TechnologyAdvice/pinnothera/commit/da3a7e5de3ef3c89b1136d1e446ff83c9915844d))
* Fix improperly interpolated policy string ([a3f2095](https://github.com/TechnologyAdvice/pinnothera/commit/a3f2095b5c78a38139af20650e7b7d5a7bf7b0ca))
* Fix queue and topic name suffixing ([651de7a](https://github.com/TechnologyAdvice/pinnothera/commit/651de7a636d48b8d6aaffb41eaba5919ca0bd0fd))
* Handle queue policy mismatch errors gracefully ([21476d2](https://github.com/TechnologyAdvice/pinnothera/commit/21476d2fdab7d2a8876211a1e0000bae13cf2af6))
* Replace array with single string in access policy ([87b130e](https://github.com/TechnologyAdvice/pinnothera/commit/87b130e3901faead8c642e54335cdece0b44fc1e))
