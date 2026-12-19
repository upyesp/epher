;; -*- lexical-binding: t; -*-
;; Bootstrap straight.el into the throwaway user-emacs-directory the way a
;; user's init file does. The README straight.el snippet assumes straight is
;; already installed; STRAIGHT_INSTALLER points at straight.el's own
;; install.el, fetched by the runner.
(defvar bootstrap-version)
(let ((bootstrap-file
       (expand-file-name "straight/repos/straight.el/bootstrap.el" user-emacs-directory))
      (bootstrap-version 7))
  (unless (file-exists-p bootstrap-file)
    (load (getenv "STRAIGHT_INSTALLER") nil t))
  (load bootstrap-file nil 'nomessage))
