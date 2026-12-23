# Changelog

## [1.1.1](https://github.com/fulldecent/zellij-about-ng/compare/v1.1.0...v1.1.1) (2026-12-23)


### Bug Fixes

* classify skipped commits by subject and ignore superseded pending releases ([ede0479](https://github.com/fulldecent/zellij-about-ng/commit/ede04797422346e775aff7af35c7091e9b102a18))
* ignore a hover that is outside the pane ([8e1d8c1](https://github.com/fulldecent/zellij-about-ng/commit/8e1d8c1b5f8ef4bab5e8269167fc025188ee6977))
* keep a labeled button continuous after an unnamed key ([791d3bf](https://github.com/fulldecent/zellij-about-ng/commit/791d3bf629eeb62bd52127737fe41930fb189d5e))
* keep two spaces after an unnamed key ([1dcebf8](https://github.com/fulldecent/zellij-about-ng/commit/1dcebf87c7a2b79aea4c4a18e3e9983e1d53a34e))
* match mixed-case feat, fix, and perf subjects ([059e6bb](https://github.com/fulldecent/zellij-about-ng/commit/059e6bb150bde3f0d5c9f36a37d426dde29bbf48))
* refresh the skipped-release baseline and keep tags on main ([e5c6d1c](https://github.com/fulldecent/zellij-about-ng/commit/e5c6d1c999c056521ab9b0e8149cf6535783e8bc))
* reverse only the key on labeled buttons ([1712566](https://github.com/fulldecent/zellij-about-ng/commit/1712566b4cb6ba01fc5f3b060e2a2958fcde7a5c))
* skip the release scan when HEAD is already published ([ffa213f](https://github.com/fulldecent/zellij-about-ng/commit/ffa213f8dd3e8b7b137c8045a83aea1558200dac))
* treat a draft release as still unpublished ([7a1f702](https://github.com/fulldecent/zellij-about-ng/commit/7a1f702737cdc0b1c79e138bf0a7ba182ac7380f))
* use a published release or the bootstrap tag as the scan baseline ([552638a](https://github.com/fulldecent/zellij-about-ng/commit/552638aef6f898f77a1b850a4d10e124776a63eb))
* use an unreleased version tag as the bootstrap scan baseline ([19a1402](https://github.com/fulldecent/zellij-about-ng/commit/19a14029b18cb86b68cf10888a93f60b126dbc24))

## [1.1.0](https://github.com/fulldecent/zellij-about-ng/compare/v1.0.0...v1.1.0) (2026-12-02)


### Features

* attest the download URL and the latest manifest ([8b556a9](https://github.com/fulldecent/zellij-about-ng/commit/8b556a9ed237db0347c7601f4a7e7b734e5be877))


### Bug Fixes

* guard draft recovery against the wrong release ([35fdbf2](https://github.com/fulldecent/zellij-about-ng/commit/35fdbf24f0d4b39f6e54233cfbb42f8656edd9a2))
* make the latest reference a valid resource descriptor ([dbbdb3f](https://github.com/fulldecent/zellij-about-ng/commit/dbbdb3f63244b64bf04af6bf68e5e42652f9e731))
* page through stored bundles and keep a valid draft ([1350bbc](https://github.com/fulldecent/zellij-about-ng/commit/1350bbc6edeac4b9f122cd84a84a99f1afe5726a))
* publish a recovered draft on the verified commit ([2282670](https://github.com/fulldecent/zellij-about-ng/commit/2282670d35333dc34a3a8896d3e610f63c9c0556))
* publish a verified draft and delete a broken one ([02b6881](https://github.com/fulldecent/zellij-about-ng/commit/02b68810264e5b3f4e81799db1f66bcec24d51c4))
* publish the release before storing its attestations ([6338c8d](https://github.com/fulldecent/zellij-about-ng/commit/6338c8d766d0c854d24ba2509df4def56e255a7a))
* recover a draft before its tag exists ([559cfd7](https://github.com/fulldecent/zellij-about-ng/commit/559cfd7bee83f657750c96267fb1c3d20e2724b1))
* require the stored attestation to match the local bundle ([b80caaf](https://github.com/fulldecent/zellij-about-ng/commit/b80caaf4788a44ac2a91dbf8bb3143f37239ec0d))
* resume attestation upload from the published sidecar ([f92f387](https://github.com/fulldecent/zellij-about-ng/commit/f92f38791b70029dfd937b94d0dca91b1ba735bc))

## [1.0.0](https://github.com/fulldecent/zellij-about-ng/compare/v0.0.0...v1.0.0) (2026-11-30)


### Features

* show release notes, tips, and setup. ([11d0f61](https://github.com/fulldecent/zellij-about-ng/commit/11d0f614c89dbcd937eae3480751776625700be4))


### Bug Fixes

* ask for the permissions the host enforces. ([07013fc](https://github.com/fulldecent/zellij-about-ng/commit/07013fcb97bd8cb40115c2106a9970ae04e0ae39))
* rename the pane after the permission grant. ([6ba0f8e](https://github.com/fulldecent/zellij-about-ng/commit/6ba0f8e540eec79c1be92777b55e68da24818622))

## Changelog

## Unreleased

- The home list covers the terminal, the inbox, session previews, the mouse, and settings.
- Release notes keep that list and title the pane About > Release Notes.
- A startup tip opens one of the 17 tips. `desktop_tip true` opens tip 13.
- The window welcome follows the built-in about plugin. Launcher repair and the desktop entry open that built-in plugin, because a file plugin cannot change the desktop integration.
- Setup opens the `configuration` alias. Writing missing keybindings into the config file is out of scope.
