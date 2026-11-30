# Changelog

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
