# Changelog

## [1.0.1](https://github.com/andrewferrier/memy/compare/v1.0.0...v1.0.1) (2026-12-30)


### Bug Fixes

* **completions:** omit hidden subcommands from shell completions ([45b5846](https://github.com/andrewferrier/memy/commit/45b5846276c840a69324f9c0e9b9e407314af99d))
* **completions:** omit hidden subcommands from shell completions ([504c1c9](https://github.com/andrewferrier/memy/commit/504c1c9b01f682b9b088a613c2719ae670bb3099))
* Package version and clippy issues ([92f308b](https://github.com/andrewferrier/memy/commit/92f308b44afeb63f1cc70e9e42621a2ae944f500))
* Update various packages ([835b8fa](https://github.com/andrewferrier/memy/commit/835b8fae7c98d6fe162f1e1e01f577389279986f))
* Use bash-preexec in bash hook when available, install hook last ([3e3f253](https://github.com/andrewferrier/memy/commit/3e3f2532d56d18ba0b7e3622a94cb1ecb5d59348))
* Use bash-preexec in bash hook when available, install hook last ([d85fc4f](https://github.com/andrewferrier/memy/commit/d85fc4fb59cb96317b55bee5a6bf2941719d3f02))

## [1.0.0](https://github.com/andrewferrier/memy/compare/v0.22.0...v1.0.0) (2026-08-16)


### ⚠ BREAKING CHANGES

* Change default sort order, introduce --sort - closes #172
* Make non-tilde paths the default.

### Features

* Add styling to help ([37c6abf](https://github.com/andrewferrier/memy/commit/37c6abff5ad22999460a0365df010fe56e2a83a3))
* Change default sort order, introduce --sort - closes [#172](https://github.com/andrewferrier/memy/issues/172) ([48fef44](https://github.com/andrewferrier/memy/commit/48fef447444e1259a1503883c9dd86c7006068b5))
* Make non-tilde paths the default. ([58b20b9](https://github.com/andrewferrier/memy/commit/58b20b9c776660f21a58b0d55400d88c15d6b29f))


### Bug Fixes

* Correct color to be a global option ([96540ab](https://github.com/andrewferrier/memy/commit/96540ab8bd2ec563860b3df4e5551ae3d9fe77ce))
* Make aliases invisible to gently discourage use ([091be98](https://github.com/andrewferrier/memy/commit/091be9808bf76be3a46a61dc007d6ad986023371))
* Update deps to fix audit issue ([b9f2186](https://github.com/andrewferrier/memy/commit/b9f2186a041af3f08f8312374b80df021f81a7ee))

## [0.22.0](https://github.com/andrewferrier/memy/compare/v0.21.0...v0.22.0) (2026-07-01)


### Features

* Add 'dir' versions of commands for NeoVim hook - closes [#171](https://github.com/andrewferrier/memy/issues/171) ([00887c5](https://github.com/andrewferrier/memy/commit/00887c5784e321de1353cdca6f4f15a17b910783))
* Support search terms in 'memy list', deprecate 'memy z' ([ec739b3](https://github.com/andrewferrier/memy/commit/ec739b3c91e78b69c02c0de71922f16e84419a5e))


### Bug Fixes

* Handle spaces in zoxide/autojump imports ([9dc2b0c](https://github.com/andrewferrier/memy/commit/9dc2b0ca5f28579f04acc284a59627f93a4d9aa2))
* Timezone-aware logic for stats ([ebb47d2](https://github.com/andrewferrier/memy/commit/ebb47d23b197488282704e71b0e39ff165e1c2f6))
* Use version number from Cargo.toml for release versions ([3019260](https://github.com/andrewferrier/memy/commit/3019260eff9f70cc355acd655b78c517e15826b2))

## [0.21.0](https://github.com/andrewferrier/memy/compare/v0.20.0...v0.21.0) (2026-06-21)


### Features

* Arch Linux install ([15b88ab](https://github.com/andrewferrier/memy/commit/15b88ab18031da86813342e61e83a1b110f705f6))


### Bug Fixes

* Don't generate manpages for hidden subcommands ([2eda9ec](https://github.com/andrewferrier/memy/commit/2eda9ec0047ec997e833d8ef2e891903c30f2be5))

## [0.20.0](https://github.com/andrewferrier/memy/compare/v0.19.2...v0.20.0) (2026-06-20)


### Features

* Add memy plugin file - closes [#159](https://github.com/andrewferrier/memy/issues/159) ([97594f9](https://github.com/andrewferrier/memy/commit/97594f96451aa2e5525f3c4cd29a336ab82e6db8))
* Implement graphs for 'stats' ([b2c8a7c](https://github.com/andrewferrier/memy/commit/b2c8a7cce9ff797e06706bcfbd9a0e88964cf945))
* Implement memy-go and memy-open aliases for shells - closes [#148](https://github.com/andrewferrier/memy/issues/148) ([aee14c6](https://github.com/andrewferrier/memy/commit/aee14c6169af00b33d44ddaac7ef067720919a3f))
* Import from jumper ([b1f8850](https://github.com/andrewferrier/memy/commit/b1f885036e1f9d3b5c50215d2f3eae323b25019b))


### Bug Fixes

* 'memy open' opens detached ([82d1a44](https://github.com/andrewferrier/memy/commit/82d1a4419b728a167d01f276d70884df9d69e640))
* Expand tildes in bash hook ([ff41a0a](https://github.com/andrewferrier/memy/commit/ff41a0a243735e0e190dc703b55006d7767fc852))
* Hide 'z' command since it only makes sense with the shell hooks ([a003ae2](https://github.com/andrewferrier/memy/commit/a003ae2973e836010f8231c0a0faba63814c54d8))
* Improve cache busting ([13547f7](https://github.com/andrewferrier/memy/commit/13547f763ca5974d6e9b9fbc79413e4861f5e0c8))
* Make 'z' honour the denylist / aging logic - closes [#150](https://github.com/andrewferrier/memy/issues/150) ([38f785b](https://github.com/andrewferrier/memy/commit/38f785b4e8add596b9302d07bab7b96f2aa5411b))


### Performance Improvements

* Significant speedup for multi-file noting ([07a2329](https://github.com/andrewferrier/memy/commit/07a23298033de4104d934a83924f7745c5b563c1))

## [0.19.2](https://github.com/andrewferrier/memy/compare/v0.19.1...v0.19.2) (2026-05-09)


### Bug Fixes

* Linux tar invocation ([54fda5d](https://github.com/andrewferrier/memy/commit/54fda5d9270876609b4a4d217d7791ec54517a32))

## [0.19.1](https://github.com/andrewferrier/memy/compare/v0.19.0...v0.19.1) (2026-05-09)


### Bug Fixes

* Release packages for MacOS ([0421ab2](https://github.com/andrewferrier/memy/commit/0421ab2e83d6dd6f308fd88a9d595bbaf6e80229))

## [0.19.0](https://github.com/andrewferrier/memy/compare/v0.18.0...v0.19.0) (2026-05-06)


### Features

* Add --output-filter to pipe through fzf etc. - closes [#116](https://github.com/andrewferrier/memy/issues/116) ([0b5faf4](https://github.com/andrewferrier/memy/commit/0b5faf4da926eb78a68f894724870e49cf232884))
* Improve description of 'z' command ([107f11a](https://github.com/andrewferrier/memy/commit/107f11af9cee8db905bf4bf445ee52c2ed46e72a))
* Provide zoxide-compatible 'z' command - closes [#139](https://github.com/andrewferrier/memy/issues/139) ([4c33032](https://github.com/andrewferrier/memy/commit/4c33032bfb5ae404706e67c10b6ff7d81d616885))


### Bug Fixes

* --fail on curl in install.sh ([299623a](https://github.com/andrewferrier/memy/commit/299623af1b98c1cd57ad4a688984f092105b4faa))
* Improve import error message ([828d994](https://github.com/andrewferrier/memy/commit/828d994d3dbc63b2ef000f6af57b950dd055cbeb))
* Improve robustness of bash hook - closes [#137](https://github.com/andrewferrier/memy/issues/137) ([903bf7e](https://github.com/andrewferrier/memy/commit/903bf7e5936f7f6b6a38902f29b981ae87893643))
* MacOS installation ([97c4bc5](https://github.com/andrewferrier/memy/commit/97c4bc5122fbe58a30394f52c2fa174ee7048b38))
* Make 'zi' more z-oxide compatible - closes [#147](https://github.com/andrewferrier/memy/issues/147) ([706b647](https://github.com/andrewferrier/memy/commit/706b64733775d6368250482f8edb33f0bd904d7f))
* Order for default selector commands - closes [#146](https://github.com/andrewferrier/memy/issues/146) ([10cc4ff](https://github.com/andrewferrier/memy/commit/10cc4ff18e4cbc5b9f39ce5b17beaf4c8ec63077))
* Test installation of memy ([400ede3](https://github.com/andrewferrier/memy/commit/400ede38f250030f59f88a97408d6bc0e05e9552))


### Performance Improvements

* Misc improvements ([5f4861e](https://github.com/andrewferrier/memy/commit/5f4861ed8578c6a6662e5da893a857e2e80eeb1e))
* Parallelize list loop ([1013c32](https://github.com/andrewferrier/memy/commit/1013c32a05c894c08be0ea73529b506f9a8d9882))

## [0.18.0](https://github.com/andrewferrier/memy/compare/v0.17.1...v0.18.0) (2026-03-02)


### Features

* **formula:** add man pages, README, and shell completions to Homebrew formula ([2652cf5](https://github.com/andrewferrier/memy/commit/2652cf50d204b8eb151a247d2d4cedbe1f056c94))

## [0.17.1](https://github.com/andrewferrier/memy/compare/v0.17.0...v0.17.1) (2026-03-02)


### Bug Fixes

* **release:** fix regex to match any tag in Formula URL, not just v-prefixed ones ([1bd873e](https://github.com/andrewferrier/memy/commit/1bd873e1c5fdfaa0e25ee47d600e7791983b76ef))

## [0.17.0](https://github.com/andrewferrier/memy/compare/v0.16.0...v0.17.0) (2026-02-23)


### Features

* Add install.sh - closes [#123](https://github.com/andrewferrier/memy/issues/123) ([4e4a65b](https://github.com/andrewferrier/memy/commit/4e4a65b4c9d68321d0046418b5af4ad4fb6cb791))
* Add MemyTelescope command - closes [#117](https://github.com/andrewferrier/memy/issues/117) ([8d3383f](https://github.com/andrewferrier/memy/commit/8d3383f888eeb848819caefdc03c07e3b5728c12))
* implement homebrew formula with automated sha256sum updates ([f1fafcd](https://github.com/andrewferrier/memy/commit/f1fafcd825e2144379ae0ced34554d70fe83fde3))
* **list:** add ls as visible alias for list command ([e03db2a](https://github.com/andrewferrier/memy/commit/e03db2a374a338729a52f7ec5f6bb8b09eb15bd2))


### Bug Fixes

* Correct order in NeoVim commands ([555223b](https://github.com/andrewferrier/memy/commit/555223b79bd1593cdd807de56f2791db13b0a2ce))
* Don't prompt to overwrite ([c7b3015](https://github.com/andrewferrier/memy/commit/c7b3015219803f22cc3b32e2d2b16a0e59390619))
* dynamically update URL version in Homebrew formula during release ([21254d6](https://github.com/andrewferrier/memy/commit/21254d6515ff5ba7fbfa5d3adcc5899385c65702))
* **list:** remove ls alias mention from usage string ([535d8e4](https://github.com/andrewferrier/memy/commit/535d8e439fe8ed0df5d73e80f7e8431a0676cf67))
* use TAG env var directly instead of reconstructing with 'v' prefix ([c327156](https://github.com/andrewferrier/memy/commit/c327156a68a030b581eb450e55b85add1b54636b))

## [0.16.0](https://github.com/andrewferrier/memy/compare/v0.15.0...v0.16.0) (2026-02-21)


### Features

* add comprehensive copilot-instructions.md and remove CONTRIBUTING.md ([97acf69](https://github.com/andrewferrier/memy/commit/97acf69f7c314fbaccdb1c239577a77194a210ab))
* add GitHub Action to re-render logo.png from logo.svg ([1504518](https://github.com/andrewferrier/memy/commit/1504518d8c02e854e56fe32061bd6cc84bb23c8f))
* Implement 'memy-cd' and rearrange README ([72ae9c8](https://github.com/andrewferrier/memy/commit/72ae9c890c1017e5520fd234be2fd987e531ea97))


### Bug Fixes

* Add FreeFont TTF installation to workflow ([ffaf65c](https://github.com/andrewferrier/memy/commit/ffaf65c4c86a4686f4a790c4769aaa1d6364f8cc))
* Cleanly split and normalize paths w/o eval - closes [#106](https://github.com/andrewferrier/memy/issues/106) ([84c2797](https://github.com/andrewferrier/memy/commit/84c2797120dcaa5e844e4a920585c22b96f85ac4))
* Correct instructions for installing bash hook ([ef78a69](https://github.com/andrewferrier/memy/commit/ef78a69312c76ff6f33f8e18f6d2197b08c7b80e))
* Evaluate CLI config before commands - closes [#93](https://github.com/andrewferrier/memy/issues/93) ([35d7266](https://github.com/andrewferrier/memy/commit/35d7266c6ae6d98f3a614a48a0f86642e7e11a7e))
* Hook will no longer error on SIGPIPE ([d4c2256](https://github.com/andrewferrier/memy/commit/d4c2256e6e11d32526ba3019beba1d949fe9d54b))
* Implement missing memy-cd command for fish - closes [#104](https://github.com/andrewferrier/memy/issues/104) ([e7c769c](https://github.com/andrewferrier/memy/commit/e7c769c0cf4a63b9eb58831d71e58ca21e6b9b51))
* make logo.svg background transparent ([f58ee29](https://github.com/andrewferrier/memy/commit/f58ee29604af1378cd03c90e8fc6e04d71f83239))
* move 'memy' text inside orange box in logo.svg ([52b7b75](https://github.com/andrewferrier/memy/commit/52b7b75e4400351506c582409ce02d5f87544948))
* move text up and clock to bottom-right corner in logo.svg ([55c154e](https://github.com/andrewferrier/memy/commit/55c154e8d93efb9ddb4d4c3a1b0ea8d9822dcac0))
* Tweak logo layout ([eddb82a](https://github.com/andrewferrier/memy/commit/eddb82a785188cfe3c2d814400d6f8f99ad3d664))
* Update svg → png conversion ([7b03a07](https://github.com/andrewferrier/memy/commit/7b03a0731c85195408cbf1e620540d578955f7bc))


### Performance Improvements

* Compare secs for more efficient maths ([5ff161c](https://github.com/andrewferrier/memy/commit/5ff161ca18c82b90dc33e091ad566a377203c91e))

## [0.15.0](https://github.com/andrewferrier/memy/compare/v0.14.0...v0.15.0) (2025-11-12)


### Features

* And message re: importing database ([1218a6e](https://github.com/andrewferrier/memy/commit/1218a6e3343f00b06d7c9c73ac3d6bead00015f8))
* Can prevent missing file deletion - closes [#90](https://github.com/andrewferrier/memy/issues/90) ([cbed029](https://github.com/andrewferrier/memy/commit/cbed02955e17acbcdb90f71b1c0b8ce2b6072919))
* Color files/dirs differently ([e080e0c](https://github.com/andrewferrier/memy/commit/e080e0c0bc5199a51ba6e1f6703422893eaae0cf))
* Introduce 'stats' command - closes [#87](https://github.com/andrewferrier/memy/issues/87) ([f5c4e36](https://github.com/andrewferrier/memy/commit/f5c4e363867f02e9ca415e895935e298ff919663))
* Support import from autojump ([3ac4071](https://github.com/andrewferrier/memy/commit/3ac40716d43c9df2c548dd56c7a5443c3516145d))
* Use PRAGMA optimize - closes [#85](https://github.com/andrewferrier/memy/issues/85) ([bed8f92](https://github.com/andrewferrier/memy/commit/bed8f921347e53377e7934e17f18359ad209ff11))


### Bug Fixes

* Don't import from autojump in bench ([b78dbc9](https://github.com/andrewferrier/memy/commit/b78dbc93b6988955febf7cfa40793229445e4939))
* Handle color="always" when not a terminal ([876bded](https://github.com/andrewferrier/memy/commit/876bded439b01d224c19016f2d6a56d01b3cbd81))
* Handle missing db_path ([047f2a9](https://github.com/andrewferrier/memy/commit/047f2a9b4ee6125af2d9e63a501a9087c3800200))
* Handle NO_COLOR consistently ([a80b2e8](https://github.com/andrewferrier/memy/commit/a80b2e83482dca31b94bc1554ec8a1c59ca626a3))
* Handle whitespace-padded --config ([9f7b620](https://github.com/andrewferrier/memy/commit/9f7b620009698ff4c8bdaac002336509263b1306))
* No warn when removing old files - closes [#91](https://github.com/andrewferrier/memy/issues/91) ([d3c4903](https://github.com/andrewferrier/memy/commit/d3c4903299265c449f3383893cda096d2ed26255))
* Remove comment about falling back to defaults ([6546a52](https://github.com/andrewferrier/memy/commit/6546a52c048f793bad9b444e5a1d9b52cc935771))
* Unix timestamps are signed, not unsigned ([55fa725](https://github.com/andrewferrier/memy/commit/55fa72518d0f06f4b7a73baa25cd110f321fb2ae))

## [0.14.0](https://github.com/andrewferrier/memy/compare/v0.13.0...v0.14.0) (2025-10-07)


### Features

* Add two default deny patterns ([3283294](https://github.com/andrewferrier/memy/commit/32832949b953b62bc04e9ea49f6ed546d05ac9ea))
* Implement use_tilde_on_list - closes [#74](https://github.com/andrewferrier/memy/issues/74) ([79b432b](https://github.com/andrewferrier/memy/commit/79b432bfc3663c9f140d297a322b8f6ab6182264))
* Include last_noted_age_days in diagnostic message ([91885ff](https://github.com/andrewferrier/memy/commit/91885ff72ec5c61686f26d7e96966164c153b0ae))


### Bug Fixes

* Expand tilde in denylist - closes [#80](https://github.com/andrewferrier/memy/issues/80) ([89a1533](https://github.com/andrewferrier/memy/commit/89a153384ac36e6cfd11a542b3a07b91726fe93c))
* Handle missing files for fish ([3e868fa](https://github.com/andrewferrier/memy/commit/3e868faf297900b2af36df869f9db672282a28cc))
* hooks - don't complain about missing files - closes [#78](https://github.com/andrewferrier/memy/issues/78) ([0f43b79](https://github.com/andrewferrier/memy/commit/0f43b79123e351680a24e3f2f3ec270b428ef001))
* Remove confusing message ([83f45d9](https://github.com/andrewferrier/memy/commit/83f45d9e5ae06125b3e3d54fa38a9c32b28b46f8))
* zsh hook - don't break other hooks ([b9fd11a](https://github.com/andrewferrier/memy/commit/b9fd11ae2f3b08e925a99c35c244ece0b8b1b145))


### Performance Improvements

* Create denylist_matcher only once ([0d24087](https://github.com/andrewferrier/memy/commit/0d24087611a9e402b2efa7d8a7c1240d5bb33427))

## [0.13.0](https://github.com/andrewferrier/memy/compare/v0.12.0...v0.13.0) (2025-09-14)


### Features

* Add template configuration to deb/RPM ([cd8465d](https://github.com/andrewferrier/memy/commit/cd8465dd947ff75e18bce42a2124fb2daf369e8a))
* Build completions into packages - closes [#67](https://github.com/andrewferrier/memy/issues/67) ([dfbdeb1](https://github.com/andrewferrier/memy/commit/dfbdeb1ba3418c16eb26aff34c295cb5ae02163b))
* Default list of denylist patterns - closes [#41](https://github.com/andrewferrier/memy/issues/41) ([d33823b](https://github.com/andrewferrier/memy/commit/d33823b51e5512167de8785d0fc463bf7a19338a))
* Don't removed deleted files right away - closes [#64](https://github.com/andrewferrier/memy/issues/64) ([5ba9329](https://github.com/andrewferrier/memy/commit/5ba9329095a95393a5252dd52f75931e2c4f8474))


### Bug Fixes

* Add missing workflow perms ([71c89ef](https://github.com/andrewferrier/memy/commit/71c89ef5b0b93cf5a111dacff1e64948dc3ad2e0))
* code scanning alert no. 2: Workflow does not contain permissions ([0658767](https://github.com/andrewferrier/memy/commit/06587672ee9d243e67cac517a09c516b6b61ebca))
* Enhance gitignore checking - closes [#70](https://github.com/andrewferrier/memy/issues/70) ([31f869b](https://github.com/andrewferrier/memy/commit/31f869bd1d382c110dc62285d0bf303751cca2a4))
* Ensure files_only conflicts with directories_only ([2ad444f](https://github.com/andrewferrier/memy/commit/2ad444f35b9ae9b6b2c65e3d954bef7594eeb2f4))
* Improve stdout handling ([ed5ff45](https://github.com/andrewferrier/memy/commit/ed5ff4568d69a3f09808431ca5505e019b37f6e5))
* Issue building RPM package ([66b3ad2](https://github.com/andrewferrier/memy/commit/66b3ad269f53395f8fb79b0bbfdc974bd2c8eec2))
* Put .deb in 'utils' category ([3d03dfd](https://github.com/andrewferrier/memy/commit/3d03dfd94cbb20174d31f7208501785c6cd36ed6))
* Simplify copy to dist ([c9f85e5](https://github.com/andrewferrier/memy/commit/c9f85e555207144b790630fbfc598cda370f9949))
* Target RPM path for memy ([6d046ef](https://github.com/andrewferrier/memy/commit/6d046efad04d71772a8ea99843ca90ca21be8127))


### Performance Improvements

* Improve import performance - closes [#65](https://github.com/andrewferrier/memy/issues/65) ([36aa10b](https://github.com/andrewferrier/memy/commit/36aa10be39bdb18e1c658948ba2e582d315bef6c))

## [0.12.0](https://github.com/andrewferrier/memy/compare/v0.11.0...v0.12.0) (2025-09-07)


### Features

* Add color support - closes [#55](https://github.com/andrewferrier/memy/issues/55) ([f27a1c6](https://github.com/andrewferrier/memy/commit/f27a1c6fc1f0017960509c68192ea026e52935b8))
* Add hooks to deb/rpm packages ([ba872c2](https://github.com/andrewferrier/memy/commit/ba872c20d543f2f7c22c0da8b43402b65a8554f6))
* Add zoxide importer - closes [#47](https://github.com/andrewferrier/memy/issues/47) ([31adec9](https://github.com/andrewferrier/memy/commit/31adec9f1fd1f11dcd6ced929c0d59dc6c9567a2))
* Import fasd DB if DB is empty - closes [#63](https://github.com/andrewferrier/memy/issues/63) ([f380d7c](https://github.com/andrewferrier/memy/commit/f380d7ca34697d9f7ae651e5f143857a748c8d75))
* Improve formatting of template config ([89cc41c](https://github.com/andrewferrier/memy/commit/89cc41c93c74325b8053a7af72014c8e7baba4c8))
* Make global opts actually global ([944414e](https://github.com/andrewferrier/memy/commit/944414ed8c245abb65d074a0190313bea743949f))
* Simplify generate-config to output on stdout ([9189ccd](https://github.com/andrewferrier/memy/commit/9189ccd12030e039eef6f4bcc017415862efc6ad))
* Write a manpage for config file ([8b214b7](https://github.com/andrewferrier/memy/commit/8b214b7880f22f72ddb2d10d457b84683f85f862))


### Bug Fixes

* Don't allow any invalid config ([e241cb8](https://github.com/andrewferrier/memy/commit/e241cb86edcfb82ec32be81f58bb76e06e25e1cd))
* Handle gracefully missing DB/config path ([b51b20e](https://github.com/andrewferrier/memy/commit/b51b20e620d5a1868395c395eb1668bc4b904b23))


### Performance Improvements

* Add benchmark for noting ([795ea8a](https://github.com/andrewferrier/memy/commit/795ea8ad5c00283e68947b11396472de65c050d9))
* Optimize cargo rebuild ([800b0bc](https://github.com/andrewferrier/memy/commit/800b0bc0c7cfedf3c35f63a4a928cc9704fce5e6))

## [0.11.0](https://github.com/andrewferrier/memy/compare/v0.10.0...v0.11.0) (2025-09-02)


### Features

* Add man pages to Debian package - closes [#60](https://github.com/andrewferrier/memy/issues/60) ([b0e7f6a](https://github.com/andrewferrier/memy/commit/b0e7f6ab0ab2b07ac471a42befb4b5ecb829e691))


### Bug Fixes

* Include full subcommand in man pages ([f986ca9](https://github.com/andrewferrier/memy/commit/f986ca9e4ad8e90ec003deb4a973a0ebfe2cca59))
* Make expand_tilde more robust ([c490234](https://github.com/andrewferrier/memy/commit/c490234c123ac09373f9cc07de4c7cab1acbd3c5))


### Performance Improvements

* Use transaction for note_path to speed up ([a470725](https://github.com/andrewferrier/memy/commit/a470725ef20531206bd70ea4ad8c866877fb510a))
* Use unstable sort ([97fe8b2](https://github.com/andrewferrier/memy/commit/97fe8b2c67ac322c21dfc7c8212b7fcb1c9150a1))

## [0.10.0](https://github.com/andrewferrier/memy/compare/v0.9.0...v0.10.0) (2025-08-31)


### Features

* Add MemyFZF command to NeoVim hook ([53ab064](https://github.com/andrewferrier/memy/commit/53ab064c46c9b706287e30e87a11268a15063c27))
* Add MemyMiniPick to NeoVim hook ([dca5442](https://github.com/andrewferrier/memy/commit/dca54427db69741b42ce033bad44709491d0a6b7))
* Provide switch dir/file command for lf - closes [#49](https://github.com/andrewferrier/memy/issues/49) ([51112dd](https://github.com/andrewferrier/memy/commit/51112dd678cc65194ad66043040191ab9276ff64))

## [0.9.0](https://github.com/andrewferrier/memy/compare/v0.8.0...v0.9.0) (2025-08-30)


### Features

* 'default', not 'template' ([1ddbab5](https://github.com/andrewferrier/memy/commit/1ddbab5c2ecad64a41b508735c660c771d00bc11))
* Add CSV output support ([e18bab8](https://github.com/andrewferrier/memy/commit/e18bab8b04ecfcee5ecbba271f1b1c927d28d854))
* Add fish and ranger hooks, and improve instructions ([9a0f3ab](https://github.com/andrewferrier/memy/commit/9a0f3ab084b42c1c5a4dfc514388e28f9b9ffe16))
* Add tracing support - closes [#45](https://github.com/andrewferrier/memy/issues/45) ([226ac4d](https://github.com/andrewferrier/memy/commit/226ac4d61a2eaa11540d58a10a63e05f48569b2a))
* JSON output - closes [#44](https://github.com/andrewferrier/memy/issues/44) ([7863d8b](https://github.com/andrewferrier/memy/commit/7863d8bfde908f4ff284736bf1134a07e64de641))


### Bug Fixes

* Change Debian build logic to build consistent name ([4ea802c](https://github.com/andrewferrier/memy/commit/4ea802c577629e1bca3a7a647534ef478fe96945))
* Remove use of unwrap() ([2e0a777](https://github.com/andrewferrier/memy/commit/2e0a777bb968290e771fd1ea3b8f887a008eb635))
* Replace atty crate ([4966216](https://github.com/andrewferrier/memy/commit/496621685856c6b95675a830d33437c56b7a22bc))
* Sort list of hooks - closes [#48](https://github.com/andrewferrier/memy/issues/48) ([1ddc24c](https://github.com/andrewferrier/memy/commit/1ddc24c6ee1dddbb9cd2d5d6b142072bd9170af9))

## [0.8.0](https://github.com/andrewferrier/memy/compare/v0.7.0...v0.8.0) (2025-08-15)


### Features

* Add more debugging output ([2321559](https://github.com/andrewferrier/memy/commit/2321559dd599dedcfda6c0566d9c60ac618d62df))
* Add NeoVim hook ([a984f02](https://github.com/andrewferrier/memy/commit/a984f0271b5be51045accaa165f3f927335ae52a))
* Add Vim hook ([e9ed9db](https://github.com/andrewferrier/memy/commit/e9ed9db07b4c8ff4639cc35184efb3345f59e882))


### Bug Fixes

* Add missing function param ([4563ed7](https://github.com/andrewferrier/memy/commit/4563ed783a1349065ba9cb147de6d66f77ba8223))
* Don't create memy XDG path if doesn't exist ([6ece3bc](https://github.com/andrewferrier/memy/commit/6ece3bceaabe1639e51e8879a0d0b8c561bb9d18))

## [0.7.0](https://github.com/andrewferrier/memy/compare/v0.6.0...v0.7.0) (2025-08-12)


### Features

* Additional debugging for CLI ([4f61374](https://github.com/andrewferrier/memy/commit/4f61374d5305a402ccfa631c421981e681d2171c))
* Additional debugging for config ([5eeeb3d](https://github.com/andrewferrier/memy/commit/5eeeb3d9434ff7563334380c177218a244eda887))
* Implement --config - closes [#31](https://github.com/andrewferrier/memy/issues/31) ([301485b](https://github.com/andrewferrier/memy/commit/301485b47fee6401a418595b05f5d8ebda1a3555))
* Improve option description ([98ac18c](https://github.com/andrewferrier/memy/commit/98ac18c3fd8f9521a885157a5cd67343e4d4f424))
* Warn if no paths are passed in to note ([401ba2d](https://github.com/andrewferrier/memy/commit/401ba2d7b53d12244971256521a5643b9d56f2c4))


### Bug Fixes

* Add denied files ignore for bash too ([5d509d0](https://github.com/andrewferrier/memy/commit/5d509d0f333b36b35fcceaaea58b4348c56eceac))
* Default PROMPT_COMMAND if not set - closes [#37](https://github.com/andrewferrier/memy/issues/37) ([a520adb](https://github.com/andrewferrier/memy/commit/a520adbd1d093911774fe67342554c81693426af))
* Error on incorrect fields in config ([0885c8e](https://github.com/andrewferrier/memy/commit/0885c8e0651c9c546ffa54fd29ed7f03e515605c))
* Warns when navigating to denied dirs - closes [#36](https://github.com/andrewferrier/memy/issues/36) ([30388e5](https://github.com/andrewferrier/memy/commit/30388e56fcae80977e3ca4dcd623733d86fc56d6))

## [0.6.0](https://github.com/andrewferrier/memy/compare/v0.5.0...v0.6.0) (2025-08-06)


### Features

* Add bash hook ([4575255](https://github.com/andrewferrier/memy/commit/457525515da14ef60a404b0dca28288ebcdcd8a4))
* Add initial zsh hook ([0acf076](https://github.com/andrewferrier/memy/commit/0acf07623d199aac8adda11e49198864aa3c0eeb))
* Add plugin capability ([5fb10a8](https://github.com/andrewferrier/memy/commit/5fb10a865a9e46bff205daff37d24b3bd7452607))
* Build man pages - closes [#27](https://github.com/andrewferrier/memy/issues/27) ([319c404](https://github.com/andrewferrier/memy/commit/319c4046e86dfda4ab3ca1f9f47253cb0b6bc9a2))
* New frecency algorithm & recency_bias option - closes [#29](https://github.com/andrewferrier/memy/issues/29) ([76d57ed](https://github.com/andrewferrier/memy/commit/76d57ed634c85d15e98029a3ba631b8363607b50))
* Produce config file annotated with comments - closes [#28](https://github.com/andrewferrier/memy/issues/28) ([4af4154](https://github.com/andrewferrier/memy/commit/4af4154a7c67c0f2b5170bf52b4dac13a87f53f5))
* Remove --include-frecency-score option ([1ec6d07](https://github.com/andrewferrier/memy/commit/1ec6d07acabded6fb0728c29d0b66fa6a74d6d67))


### Bug Fixes

* Expand tilde when noting - closes [#32](https://github.com/andrewferrier/memy/issues/32) ([4f71a24](https://github.com/andrewferrier/memy/commit/4f71a2470fde9b5e964bcca3dec74ad740666130))
* Sort list of hooks ([1f4fe4f](https://github.com/andrewferrier/memy/commit/1f4fe4fc901294c0e91a28c66b80d408702b472c))


### Performance Improvements

* Reduce size of dependencies ([fb28641](https://github.com/andrewferrier/memy/commit/fb286412b27c8675a2b0757b34ad79ea170b016e))

## [0.5.0](https://github.com/andrewferrier/memy/compare/v0.4.0...v0.5.0) (2025-07-27)


### Features

* Add denied_files_on_list config for 'list' command ([3d30097](https://github.com/andrewferrier/memy/commit/3d30097fb8e6f4820719cc94ba3dc98751995a07))
* gitignore pattern, add denied_files_warn_on_note ([087e142](https://github.com/andrewferrier/memy/commit/087e14272ae678f2599f9bbde702acd9de63a179))
* More aggressively prefer recent files ([643f8d5](https://github.com/andrewferrier/memy/commit/643f8d5b80c84207e8d7bd9be8c4ec3b72d8d887))
* Rename to missing_files_warn_on_note ([1b13ad0](https://github.com/andrewferrier/memy/commit/1b13ad0a5818d4bb7b06909d500b311a2289a53f))


### Bug Fixes

* Add aider* to gitignore ([c76fe77](https://github.com/andrewferrier/memy/commit/c76fe778daa718bb903432c9178e6b2847794c00))


### Performance Improvements

* Cache config load - closes [#22](https://github.com/andrewferrier/memy/issues/22) ([70fd476](https://github.com/andrewferrier/memy/commit/70fd4760774b7ecd03870408094aae779af6e36f))
* Reduce dependencies ([4566568](https://github.com/andrewferrier/memy/commit/45665686ade26059a97db82d1caf62fc0b17377e))
* Use metadata to detect file existence ([f21ead5](https://github.com/andrewferrier/memy/commit/f21ead5f5920500c7af04fb7aa4a471d1d86d2ce))

## [0.4.0](https://github.com/andrewferrier/memy/compare/v0.3.0...v0.4.0) (2025-07-20)


### Features

* Add RELEASE_PAT token ([1b3ef3d](https://github.com/andrewferrier/memy/commit/1b3ef3de862e5851515806440ae4e5868f522067))


### Bug Fixes

* Dummy ([b315971](https://github.com/andrewferrier/memy/commit/b315971034a08f71c593691130df3f83519e4d80))

## [0.3.0](https://github.com/andrewferrier/memy/compare/v0.2.0...v0.3.0) (2025-07-20)


### Features

* Add missing-files-on-note-warn config param ([be8c38a](https://github.com/andrewferrier/memy/commit/be8c38ac298fa65cfff14f635b5750a0db1e68a9))
* Rename denylist_silent to denylist ([fb0177e](https://github.com/andrewferrier/memy/commit/fb0177ef8a1331ae5c63a3caad9936a21d1d52f1))
* Support generate-config &lt;filename&gt; - closes [#19](https://github.com/andrewferrier/memy/issues/19) ([932f8b4](https://github.com/andrewferrier/memy/commit/932f8b419d6274de85e76fa317ffc1ec5767b84c))

## [0.2.0](https://github.com/andrewferrier/memy/compare/v0.1.0...v0.2.0) (2025-07-18)


### Features

* --list, --note now subcommands - closes [#4](https://github.com/andrewferrier/memy/issues/4) ([b809a0f](https://github.com/andrewferrier/memy/commit/b809a0fa1ea5ebb534fa8c6a5395ded869ff7e71))
* ~/.local/state rather than ~/.cache for DB - closes [#8](https://github.com/andrewferrier/memy/issues/8) ([cc0da56](https://github.com/andrewferrier/memy/commit/cc0da56bc259077a40be85c206da917353ced0fa))
* Add --verbose and --debug flags - closes [#16](https://github.com/andrewferrier/memy/issues/16) ([d3c7140](https://github.com/andrewferrier/memy/commit/d3c7140e1710bba1d64f6e79b9cd44ac4549b065))
* Add generate-config command ([f4411ad](https://github.com/andrewferrier/memy/commit/f4411ada9082ad1a923c769ca59a61cc64348780))
* Add git version in --version ([b9849f5](https://github.com/andrewferrier/memy/commit/b9849f5fd69106aa9b81ca06221e106aba387f9b))
* Add support for outputting shell completions ([e664cf4](https://github.com/andrewferrier/memy/commit/e664cf498f52e81597339a5ce319f2b0e8aee64b))
* Implement logic to check database version - closes [#13](https://github.com/andrewferrier/memy/issues/13) ([9d47fc9](https://github.com/andrewferrier/memy/commit/9d47fc9fda004b310baa07ba67d23b625ad33afb))
* Implement path denylist - closes [#1](https://github.com/andrewferrier/memy/issues/1) ([428b347](https://github.com/andrewferrier/memy/commit/428b3476ea999d423a60b180080c7eddf7390ac4))
* normalize_symlinks_on_note option - closes [#12](https://github.com/andrewferrier/memy/issues/12) ([9ac62e3](https://github.com/andrewferrier/memy/commit/9ac62e39f1a9aa5f7fd90b30d394227e8b42991d))
* Print out db_path in debug output ([f287837](https://github.com/andrewferrier/memy/commit/f287837643ebf2f9f060208be93e41ef88cc2caa))


### Bug Fixes

* False +ve on dead code ([909d59a](https://github.com/andrewferrier/memy/commit/909d59a0da312d9e412a5a9f7b35ec8a265d614d))
* Use integer timestamps, not text ([912a2ac](https://github.com/andrewferrier/memy/commit/912a2aca725575cfe7e9ad1d391e44f39c08b0f8))

## 0.1.0 (2025-07-15)


### Features

* Add --files/--dirs only flags ([3aa2f83](https://github.com/andrewferrier/memy/commit/3aa2f83d8a162926b26ce4c9f09d23575267d63a))
* Add option to include frecency score ([046f152](https://github.com/andrewferrier/memy/commit/046f15290fe3a98a7dc4dae84400e6862d392938))
* Add some logging ([30c84f5](https://github.com/andrewferrier/memy/commit/30c84f55f4db984632adfc032daf9ee37ecb9eb1))
* First version ([e4ffe44](https://github.com/andrewferrier/memy/commit/e4ffe441ccd7db34ef9bc275cb7a876203a3ab4e))
* Remove recency bias as an option ([e2ae174](https://github.com/andrewferrier/memy/commit/e2ae174cd51a714bcc6851d2d82f556536b58299))


### Bug Fixes

* Remove files from DB once deleted ([504d5c7](https://github.com/andrewferrier/memy/commit/504d5c70905e8ee371ea222760dec9b4875d1db1))
