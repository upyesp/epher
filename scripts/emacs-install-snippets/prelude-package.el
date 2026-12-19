;; -*- lexical-binding: t; -*-
;; Minimal package.el environment for the package-vc and use-package :vc
;; snippets. The runner already points user-emacs-directory and
;; package-user-dir at throwaway TEST_HOME and TEST_PKGD directories before
;; loading this file; package-initialize and use-package loading stand in
;; for a user's init file, which the snippets assume has already run.
(require 'package)
(package-initialize)
(require 'package-vc)
(setq package-vc-selected-packages nil)
(require 'use-package)
