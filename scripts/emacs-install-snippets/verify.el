;; -*- lexical-binding: t; -*-
;; Acceptance check shared by all four git routes: epher is found from the
;; isolated install directories, loads, and defines epher-mode. Any failure
;; makes Emacs exit nonzero and the runner fail the route.
(require 'subr-x)
(let* ((home (file-name-as-directory
              (file-truename (expand-file-name (getenv "TEST_HOME")))))
       (pkgd (file-name-as-directory
              (file-truename (expand-file-name (getenv "TEST_PKGD")))))
       (lib (locate-library "epher")))
  (unless lib
    (error "epher is not on load-path after the install snippet"))
  (let ((real (file-truename lib)))
    (unless (or (string-prefix-p home real)
                (string-prefix-p pkgd real))
      (error "epher loaded from outside the throwaway directories: %s" lib))
    (require 'epher)
    (unless (fboundp 'epher-mode)
      (error "epher-mode is not defined after loading epher"))
    (message "RESULT library=%s epher-mode=%s"
             (file-relative-name real home)
             (and (fboundp 'epher-mode) t))))
