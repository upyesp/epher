;; -*- lexical-binding: t; -*-
;; Minimal package.el environment for the package-vc and use-package :vc
;; snippets. The runner supplies throwaway TEST_HOME and TEST_PKGD
;; directories; package-initialize and use-package loading stand in for a
;; user's init file, which the snippets assume has already run.
(require 'package)
(setq user-emacs-directory (getenv "TEST_HOME"))
(setq package-user-dir (getenv "TEST_PKGD"))
(package-initialize)
(require 'package-vc)
(setq package-vc-selected-packages nil)
(require 'use-package)
