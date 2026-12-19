;;; extract.el --- Pull the Emacs git install snippets out of the README -*- lexical-binding: t; -*-

;; The check runs the snippets in clients/emacs/README.md themselves, not a
;; second copy kept by CI. This script finds the four git install routes by
;; the entry point each fenced elisp block calls, writes every block verbatim
;; to <out>/<route>.el, writes the extracted route names to <out>/routes, and
;; fails when a route is missing or appears twice.
;;
;; Inputs come from the environment:
;;   EPHER_README       path to clients/emacs/README.md
;;   EPHER_SNIPPET_DIR  output directory for the extracted .el files and
;;                      the route list

;;; Code:

(require 'subr-x)

(defconst check-emacs--routes
  '("package-vc" "use-package-vc" "straight" "elpaca")
  "The git install routes the README is expected to document.")

(defun check-emacs--route-of (body)
  "Return the install route BODY implements, or nil for other elisp blocks."
  (let ((matches nil))
    (when (string-match-p "(package-vc-install" body)
      (push "package-vc" matches))
    (when (and (string-match-p "(use-package" body)
               (string-match-p ":vc" body))
      (push "use-package-vc" matches))
    (when (string-match-p "(straight-use-package" body)
      (push "straight" matches))
    (when (string-match-p "(elpaca" body)
      (push "elpaca" matches))
    (cond
     ((null matches) nil)
     ((cdr matches)
      (error "one elisp block matches several routes: %s"
             (string-join (nreverse matches) ", ")))
     (t (car matches)))))

(defun check-emacs--extract (readme outdir)
  "Extract the git install snippets from README into OUTDIR."
  (let ((blocks nil))
    (with-temp-buffer
      (insert-file-contents readme)
      (goto-char (point-min))
      (while (search-forward "\r\n" nil t)
        (replace-match "\n"))
      (goto-char (point-min))
      (while (re-search-forward "^```\\(?:elisp\\|emacs-lisp\\)[ \t]*$" nil t)
        (let ((start-line (line-number-at-pos (match-beginning 0))))
          (forward-line 1)
          (let ((beg (point)))
            (unless (re-search-forward "^```[ \t]*$" nil t)
              (error "unterminated elisp block starting at line %d" start-line))
            (let* ((body (buffer-substring-no-properties beg (match-beginning 0)))
                   (route (check-emacs--route-of body)))
              (when route
                (when (assoc route blocks)
                  (error "README has more than one git install snippet for %s (line %d)"
                         route start-line))
                (push (cons route body) blocks)
                (message "extracted %s from README line %d" route start-line)))))))
    (dolist (route check-emacs--routes)
      (unless (assoc route blocks)
        (error "README has no git install snippet for %s" route)))
    (make-directory outdir t)
    (dolist (route check-emacs--routes)
      (let ((file (expand-file-name (concat route ".el") outdir)))
        (with-temp-file file
          (insert (cdr (assoc route blocks))))
        (message "wrote %s" file)))
    (with-temp-file (expand-file-name "routes" outdir)
      (dolist (route check-emacs--routes)
        (insert route "\n")))))

(let ((readme (getenv "EPHER_README"))
      (outdir (getenv "EPHER_SNIPPET_DIR")))
  (condition-case err
      (progn
        (unless (and readme outdir)
          (error "set EPHER_README and EPHER_SNIPPET_DIR"))
        (check-emacs--extract readme outdir))
    (error
     (message "check-emacs snippets: %s" (error-message-string err))
     (kill-emacs 1))))

;;; extract.el ends here
