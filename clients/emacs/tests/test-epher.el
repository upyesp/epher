;;; test-epher.el --- ERT suite for the epher Emacs client -*- lexical-binding: t; -*-

;; SPDX-License-Identifier: MIT

;;; Commentary:

;; The elisp suite for clients/emacs/epher.el, run by clients/emacs/tests
;; (one command, emacs --batch, `ert-run-tests-batch-and-exit').  It is the
;; verification backbone for the run-pane tickets (#400).
;;
;; Two layers, the seams the client actually exposes:
;;
;; - Pure render tests over the pane plists the language server puts on
;;   the `epher/run' wire (the shapes `epher-run--pane-line-rows' and
;;   `epher-run--statement-rows' consume): the pane tier faces, the
;;   verdict glyphs, the list fold, the answer mark, the silent const
;;   (ADR-0078, ADR-0079, ADR-0080).  No server needed.
;;
;; - One full-path test that spawns the real epher-lsp binary, attaches
;;   eglot to a visiting buffer the way `epher--maybe-start-lsp' drives
;;   `eglot-ensure' (batch has no command loop, so the deferred connect
;;   runs directly), sends the script through `epher-run', and asserts on
;;   the `*epher run*' buffer: transcript echoes, tier faces, the answer
;;   mark, the fold overlays.
;;
;; The full-path tests need a built server; the runner defaults to the
;; repository's target/debug/epher-lsp and accepts a path or EPH_TEST_LSP.

;;; Code:

(require 'ert)
(require 'cl-lib)
(require 'eglot)
(require 'epher)

(defconst epher-test--this-file (or load-file-name buffer-file-name)
  "This file's location; anchors the default server path.")

(defconst epher-test--lsp-path
  (or (getenv "EPH_TEST_LSP")
      (expand-file-name "target/debug/epher-lsp"
                        (expand-file-name "../../.."
                                          (file-name-directory
                                           epher-test--this-file))))
  "The epher-lsp binary the full-path tests spawn.
The runner sets EPH_TEST_LSP; without it, the repository's debug
build.")

(defun epher-test--attach ()
  "Attach eglot to the current epher-mode buffer, without a command loop.
`epher--maybe-start-lsp' hands off to `eglot-ensure', which defers
the connect to post-command-hook; batch has no command loop.  The
same connect path runs directly here: the public `eglot' entry, a
thin `eglot--connect' wrapper whose five arguments kept their shape
from Emacs 29's eglot through Emacs 31's, then
`eglot--maybe-activate-editing-mode', the function `eglot-ensure'
defers to, which flips the buffer to managed and signals
textDocument/didOpen.  Returns the server."
  (let* ((default-directory (file-name-directory buffer-file-name))
         ;; the project the way eglot computes it for a file outside
         ;; any vc repository, the temporary script's case
         (project (or (project-current)
                      (cons 'transient default-directory))))
    (eglot '(epher-mode) project 'eglot-lsp-server
           (list epher-test--lsp-path) '("epher")))
  (eglot--maybe-activate-editing-mode)
  (or (eglot-current-server)
      (ert-skip "eglot did not attach to the script buffer")))

(defvar epher-test--dir nil)
(defvar epher-test--file nil)
(defvar epher-test--script-buffer nil)
(defvar epher-test--servers nil)

(defmacro epher-test--with-script (text &rest body)
  "Run BODY with TEXT visited in an epher-mode buffer, server attached.
The script buffer, the server, the run buffer, eglot's event
buffers, and the temporary directory all clean up, error or not."
  (declare (indent 1))
  `(let* ((epher-test--dir (make-temp-file "epher-ert" t))
          (epher-test--file (expand-file-name "script.epher" epher-test--dir))
          (epher-test--script-buffer
           (progn (with-temp-file epher-test--file (insert ,text))
                  (find-file-noselect epher-test--file)))
          (epher-test--servers nil))
     (unwind-protect
         (with-current-buffer epher-test--script-buffer
           ;; the autostart path defers to post-command-hook, which
           ;; batch has none of; the tests attach directly instead.
           (let ((epher-lsp-autostart nil))
             (epher-mode))
           (push (epher-test--attach) epher-test--servers)
           ,@body)
       (dolist (server epher-test--servers)
         (ignore-errors (eglot-shutdown server)))
       (let ((kill-buffer-query-functions nil))
         (when (buffer-live-p epher-test--script-buffer)
           (kill-buffer epher-test--script-buffer))
         ;; the run buffers are named per script (ticket #408); the
         ;; prefix reaches them all
         (dolist (buffer (buffer-list))
           (when (string-match-p "\\`\\*epher run" (buffer-name buffer))
             (ignore-errors (kill-buffer buffer))))
         (dolist (buffer (buffer-list))
           (when (string-match-p "\\`\\*EGLOT" (buffer-name buffer))
             (ignore-errors (kill-buffer buffer)))))
       (ignore-errors (delete-directory epher-test--dir t)))))

(defun epher-test--find-row (regexp)
  "The first line of the current buffer matching REGEXP: (BEG . TEXT).
The row's text properties ride BEG.  nil when nothing matches."
  (save-excursion
    (goto-char (point-min))
    (catch 'epher-test-row
      (while (not (eobp))
        (let ((beg (line-beginning-position))
              (text (buffer-substring (line-beginning-position)
                                      (line-end-position))))
          (when (string-match regexp text)
            (throw 'epher-test-row (cons beg text))))
        (forward-line 1))
      nil)))

;;; The pane contract (pure render, ADR-0078)

(ert-deftest epher-test/pane/setup-echo-dims ()
  "The setup echo renders dim: the tier face, the verbatim copy."
  (let ((pair (epher-run--pane-line-rows
               '(:kind "setup" :text "= 10" :segments ["= 10"])
               78 "= 10")))
    (should (= (length (car pair)) 1))
    (let ((row (car (car pair))))
      (should (equal row "  = 10"))
      (should (eq (get-text-property 0 'face row) 'epher-run-setup-face))
      (should (equal (get-text-property 0 'epher-verbatim row) "= 10")))))

(ert-deftest epher-test/pane/labeled-result-keeps-the-success-color ()
  "A labeled result renders full weight: the success face."
  (let ((pair (epher-run--pane-line-rows
               '(:kind "labeled"
                 :text "sample mean: 81.3"
                 :segments ["= sample mean: 81.3"])
               78 "= sample mean: 81.3")))
    (should (eq (get-text-property 0 'face (car (car pair))) 'success))))

(ert-deftest epher-test/pane/error-is-its-own-tier ()
  "A failure keeps its raw message and renders the error face (ADR-0079).
The wire carries no `error: ' prefix; the display alone is the
failure's text."
  (let ((message "parse error: unexpected end of input")
        (pair (epher-run--pane-line-rows
               '(:kind "error"
                 :text "parse error: unexpected end of input"
                 :segments ["parse error: unexpected end of input"])
               78 "parse error: unexpected end of input")))
    (should (= (length (car pair)) 1))
    (let ((row (car (car pair))))
      (should (equal row (concat "  " message)))
      (should (eq (get-text-property 0 'face row) 'error))
      (should (equal (get-text-property 0 'epher-verbatim row) message)))))

(ert-deftest epher-test/pane/verdict-wears-its-glyph ()
  "A verdict line opens with its glyph (ADR-0078 R6): check or cross."
  (let ((yes (epher-run--pane-line-rows
              '(:kind "labeled" :verdict t
                :text "prime : true" :segments ["= prime : true"])
              78 "= prime : true"))
        (no (epher-run--pane-line-rows
             '(:kind "labeled" :verdict :json-false
               :text "prime : false" :segments ["= prime : false"])
             78 "= prime : false")))
    ;; the two-space voice prefix rides the glyph row
    (should (string-prefix-p "  ✓ " (car (car yes))))
    (should (string-prefix-p "  ✗ " (car (car no))))))

(ert-deftest epher-test/pane/matrix-grid-pads-its-columns ()
  "A matrix renders as padded, right-aligned grid rows (ADR-0078 R3)."
  (let ((pair (epher-run--pane-line-rows
               '(:kind "setup" :text "matrix"
                 :segments ["matrix"]
                 :grid (:cells [["1" "200"] ["30" "4"]]
                        :widths [2 3]
                        :prefix ""
                        :suffix ""))
               78 "matrix")))
    (should (= (length (car pair)) 2))
    (should (equal (nth 0 (car pair)) "   1  200"))
    (should (equal (nth 1 (car pair)) "  30    4"))))

(ert-deftest epher-test/pane/empty-grid-is-prefix-and-suffix ()
  "An empty matrix collapses to its wire prefix and suffix."
  (let ((pair (epher-run--pane-line-rows
               '(:kind "setup" :text "empty" :segments ["empty"]
                 :grid (:cells [] :widths [] :prefix "= " :suffix " end"))
               78 "empty")))
    (should (equal (car pair) (list "  =  end")))))

(ert-deftest epher-test/pane/long-list-folds-its-tail ()
  "A list past the fold threshold shows the head with (+n more) (ADR-0078 R3).
The fold count rides the first tail row, the overlay's anchor."
  (let* ((elements (vconcat (mapcar #'number-to-string (number-sequence 1 24))))
         (pair (epher-run--pane-line-rows
                (list :kind "setup" :text "list" :segments []
                      :list (list :elements elements :hidden 4
                                  :prefix "= " :suffix ""))
                78 "list")))
    (should (string-match-p (regexp-quote "(+4 more)") (nth 0 (car pair))))
    ;; the four hidden elements wrap onto one continuation row here
    (should (= (cdr pair) 1))
    (should (equal (nth 1 (car pair)) "  21, 22, 23, 24"))
    (should (= (get-text-property 0 'epher-fold-count (nth 1 (car pair))) 1))))

(ert-deftest epher-test/pane/wrap-keeps-rows-inside-the-width ()
  "Soft-break rows never exceed the width; continuations indent (ADR-0078 R2)."
  (let* ((text "alpha beta gamma delta epsilon zeta")
         (rows (car (epher-run--pane-line-rows
                     (list :kind "setup" :text text :segments (vector text))
                     12 text))))
    (should (> (length rows) 1))
    (should (string-prefix-p "  " (nth 0 rows)))
    (dolist (row (cdr rows))
      (should (<= (length row) 12))
      (should (string-prefix-p "  " row)))))

;;; The statement contract (ADR-0078 R4, ADR-0080)

;; The wire statements the statement tests share: one statement the
;; run judged the answer (`presentation.answer' t), one it did not.
;; The shapes are what `statements_json' puts on the `epher/run' wire
;; for a plain script, decoded the way the client's jsonrpc reply
;; decodes (plists, vectors, :json-false).
(defconst epher-test--answer-statement
  '(:source "r > 1" :display "= true" :error :json-false
    :presentation (:answer t
                   :lines [(:kind "setup"
                             :text "true"
                             :segments ["= true"])]))
  "A statement the run judged the answer (ADR-0078 R4).")

(defconst epher-test--setup-statement
  '(:source "r * 2" :display "= 10" :error :json-false
    :presentation (:answer :json-false
                   :lines [(:kind "setup"
                             :text "= 10"
                             :segments ["= 10"])]))
  "A statement the run did not judge the answer.")

(ert-deftest epher-test/statement/answer-carries-the-mark ()
  "The run's answer statement marks its rows for the answer tier."
  (let ((pair (epher-run--statement-rows epher-test--answer-statement 78)))
    (should (eq (cdr pair) t))
    (should (> (length (car pair)) 0))
    (dolist (row (car pair))
      (should (eq (get-text-property 0 'epher-answer row) t)))))

(ert-deftest epher-test/statement/answer-renders-bold-not-dim ()
  "The answer statement's rows render bold (ticket #404), the tier
face `epher-run-answer-face', not the setup echo's dim face.
Setup rows of a statement that is not the answer keep the dim
face, exactly as before."
  (let ((answer (epher-run--statement-rows epher-test--answer-statement 78))
        (setup (epher-run--statement-rows epher-test--setup-statement 78)))
    (dolist (row (car answer))
      (should (eq (get-text-property 0 'face row)
                  'epher-run-answer-face))
      (should (eq (get-text-property 0 'epher-answer row) t)))
    (dolist (row (car setup))
      (should (eq (get-text-property 0 'face row)
                  'epher-run-setup-face))
      (should (null (get-text-property 0 'epher-answer row))))))

(ert-deftest epher-test/statement/markdown-fence-answer-renders-bold ()
  "A run over a markdown document composes (ADR-0088, ticket #404):
the statements ride the fence run's wire shape, anchored at their
markdown lines, and the answer fence carries `presentation.answer'
t, the exact plists the fence run pins in
`the_run_anchors_statements_and_the_answer_to_markdown_lines' in
crates/lsp/tests/markdown.rs, decoded the way the client's
jsonrpc reply decodes.  Through the pure seam the answer fence's
rows render bold and marked, the first fence's echo stays dim, and
no markdown-mode is involved."
  (let* ((statements
          (list
           ;; `a = 5' inside the first fence, markdown line 1.
           '(:display "= 5" :error :json-false :line 1
             :presentation (:answer :json-false
                            :lines [(:kind "setup"
                                      :segments ["= 5"]
                                      :text "= 5")]))
           ;; `a * 2' inside the second fence, markdown line 7: the
           ;; run's answer.
           '(:display "= 10" :error :json-false :line 7
             :presentation (:answer t
                            :lines [(:kind "setup"
                                      :segments ["= 10"]
                                      :text "= 10")]))))
         (first-fence (epher-run--statement-rows (nth 0 statements) 78))
         (answer-fence (epher-run--statement-rows (nth 1 statements) 78)))
    ;; The fence anchors survive untouched for the results pane's
    ;; links back into the markdown lines.
    (should (= (plist-get (nth 0 statements) :line) 1))
    (should (= (plist-get (nth 1 statements) :line) 7))
    ;; The answer fence renders bold, marked as the answer.
    (should (eq (cdr answer-fence) t))
    (should (> (length (car answer-fence)) 0))
    (dolist (row (car answer-fence))
      (should (eq (get-text-property 0 'face row)
                  'epher-run-answer-face))
      (should (eq (get-text-property 0 'epher-answer row) t)))
    ;; The first fence's echo keeps the dim setup tier, no mark.
    (should (null (cdr first-fence)))
    (dolist (row (car first-fence))
      (should (eq (get-text-property 0 'face row)
                  'epher-run-setup-face))
      (should (null (get-text-property 0 'epher-answer row))))))

(ert-deftest epher-test/statement/non-answer-rows-unmarked ()
  "A statement that is not the answer carries no answer mark."
  (let ((pair (epher-run--statement-rows epher-test--setup-statement 78)))
    (should (null (cdr pair)))
    (dolist (row (car pair))
      (should (null (get-text-property 0 'epher-answer row))))))

(ert-deftest epher-test/statement/silent-const-has-no-rows ()
  "A silent const binds without a display (ADR-0080): no rows at all."
  (let ((pair (epher-run--statement-rows
               '(:source "const r = 5" :display nil :error :json-false) 78)))
    (should (null (car pair)))
    (should (null (cdr pair)))))

;;; The fold toggle (pure, no server)

(ert-deftest epher-test/run/toggle-fold-survives-the-default-spec ()
  "The `t' toggle works on the default t spec too (ticket #401).
A fresh special-mode buffer's invisibility spec is the default t,
not a list, and `epher-run--toggle-fold' used to raise there
before the run pane ever got to shape it.  In a buffer shaped
like the run pane, the toggle folds, unfolds, and refolds without
error."
  (with-temp-buffer
    (should (eq buffer-invisibility-spec t))
    (insert "head row\nhidden tail row\n")
    (let ((overlay (make-overlay (progn (goto-char (point-min))
                                        (forward-line 1)
                                        (point))
                                 (point-max))))
      (overlay-put overlay 'invisible 'epher-run-fold)
      ;; fold on: the default t installs as a list naming the fold
      (epher-run--toggle-fold)
      (should (and (listp buffer-invisibility-spec)
                   (memq 'epher-run-fold buffer-invisibility-spec)))
      (should (invisible-p 12))
      ;; fold off: the fold leaves the spec, the tail shows
      (epher-run--toggle-fold)
      (should-not (memq 'epher-run-fold buffer-invisibility-spec))
      (should-not (invisible-p 12))
      ;; fold on again
      (epher-run--toggle-fold)
      (should (memq 'epher-run-fold buffer-invisibility-spec))
      (should (invisible-p 12)))))

;;; The missing-server notice (pure, no server)

;; The seam is the echo area: `message' is what a notice is, so the
;; recorder stands in for it, and `executable-find' stands in for the
;; PATH lookup. Nothing else is mocked.

(defmacro epher-test--with-notice-capture (found &rest body)
  "Run BODY with the server FOUND on PATH and `message' recorded.
The notices land in `epher-test--notices', newest first; the
autostart gate is on, as in a default setup."
  (declare (indent 1))
  `(let ((epher-test--notices nil))
     (cl-letf (((symbol-function 'executable-find)
                (lambda (_command &optional _remote) ,found))
               ((symbol-function 'message)
                (lambda (format &rest args)
                  (push (apply #'format format args)
                        epher-test--notices)))
               ((symbol-function 'eglot-ensure) (lambda ())))
       (let ((epher-lsp-autostart t))
         ,@body))))

(defvar epher-test--notices nil)

(ert-deftest epher-test/notice/missing-server-says-so-once ()
  "A missing server binary explains itself exactly once per buffer
(ticket #408): the notice names the binary, the features that stay
inactive, and the install instructions; re-activating the mode or
running more commands never repeats it."
  (with-temp-buffer
    (epher-test--with-notice-capture nil
      (epher-mode)
      (should (= (length epher-test--notices) 1))
      (let ((notice (car epher-test--notices)))
        (should (string-match-p "epher-lsp" notice))
        (should (string-match-p "inactive" notice))
        (should (string-match-p
                 (regexp-quote "https://epher.org/ide.html#any-lsp")
                 notice)))
      ;; the mode again, then the start helper again: still one notice
      (epher-mode)
      (epher--maybe-start-lsp)
      (should (= (length epher-test--notices) 1)))))

(ert-deftest epher-test/notice/autostart-off-stays-quiet ()
  "With `epher-lsp-autostart' off the client never notices (ticket
#408): the user runs the server through lsp-mode or starts it by
hand, so a missing PATH entry is expected, not a degrade."
  (with-temp-buffer
    (epher-test--with-notice-capture nil
      (let ((epher-lsp-autostart nil))
        (epher-mode)
        (should (null epher-test--notices))))))

(ert-deftest epher-test/notice/present-server-stays-quiet ()
  "A present server binary produces no notice (ticket #408)."
  (with-temp-buffer
    (epher-test--with-notice-capture t
      (epher-mode)
      (should (null epher-test--notices)))))

;;; The run buffer's name (pure, no server)

(ert-deftest epher-test/run/buffer-name-follows-the-script ()
  "The run buffer is named per script (ticket #408): the name
carries the script buffer's name, so two scripts land in two
reachable transcripts and re-running one script finds its own
buffer again."
  (with-temp-buffer
    (rename-buffer "alpha.epher")
    (should (equal (epher-run--buffer-name (current-buffer))
                   "*epher run: alpha.epher*")))
  (with-temp-buffer
    (rename-buffer "notes.md")
    (should (equal (epher-run--buffer-name (current-buffer))
                   "*epher run: notes.md*"))))

;;; The markdown run key (ticket #429; markdown-mode is third-party)

;; markdown-mode is a third-party package the suite never installs;
;; local runs without it skip the markdown-mode tests.  CI installs a
;; pinned copy (see .github/workflows/emacs-lint.yml), so they run there.
;; The mechanism itself (a minor mode map outranking the major mode
;; map on the documented key) is tested against a built-in stand-in
;; that collides the same way, so it runs everywhere.

(defun epher-test--require-markdown-mode ()
  "Load markdown-mode, third-party and optional; nil when absent.
The suite's batch Emacs skips the init file, so a package-installed
copy is not on the load path on its own; the look through
`package-user-dir' covers that the way `package-initialize' would,
without running the rest of package.el's setup.  CI installs a
pinned markdown-mode, so the markdown tests run there; local runs
without it skip them (ticket #429)."
  (or (and (locate-library "markdown-mode")
           (require 'markdown-mode nil t))
      (ignore-errors
        (require 'package)
        (setq load-path
              (append (directory-files package-user-dir t
                                       "\\`markdown-mode" t)
                      load-path))
        (and (locate-library "markdown-mode")
             (require 'markdown-mode nil t)))))

(defvar epher-test--shadow-mode-map
  (let ((map (make-sparse-keymap)))
    (define-key map (kbd "C-c C-c") #'forward-word)
    map)
  "A major mode map owning `C-c C-c', the collision markdown-mode has.
`epher-test--shadow-mode' carries it, so the lookup-order tests
need no third-party package.")

(define-derived-mode epher-test--shadow-mode fundamental-mode "shadow"
  "Major mode standing in for markdown-mode in the keymap tests.
Its map binds `C-c C-c', so it collides with the run key exactly
the way markdown-mode does (ticket #429).")

(ert-deftest epher-test/markdown-key/run-mode-outranks-the-major-mode-map ()
  "The run mode's map outranks the major mode map on the run key
(ticket #429): on, `C-c C-c' resolves to `epher-run'; off, the
major mode's own command returns; and a sibling buffer of the same
major mode never sees the run key, so the arming stays
buffer-local.  `epher-test--shadow-mode' stands in for
markdown-mode here, so this runs where markdown-mode is absent."
  (with-temp-buffer
    (epher-test--shadow-mode)
    (should (eq (key-binding (kbd "C-c C-c")) #'forward-word))
    (epher-markdown-run-mode 1)
    (should (eq (key-binding (kbd "C-c C-c")) #'epher-run))
    ;; the arming is this buffer's alone: a sibling of the same major
    ;; mode keeps its own command
    (with-temp-buffer
      (epher-test--shadow-mode)
      (should (null epher-markdown-run-mode))
      (should (eq (key-binding (kbd "C-c C-c")) #'forward-word)))
    (should (eq (key-binding (kbd "C-c C-c")) #'epher-run))
    ;; off, the major mode's command is back
    (epher-markdown-run-mode -1)
    (should (null epher-markdown-run-mode))
    (should (eq (key-binding (kbd "C-c C-c")) #'forward-word))))

(ert-deftest epher-test/markdown-key/epher-mode-keeps-its-run-key ()
  "The run key keeps its `epher-mode' binding (ticket #429 guard):
the markdown work adds a buffer-local minor mode, it never touches
`epher-mode-map'."
  (with-temp-buffer
    (let ((epher-lsp-autostart nil))
      (epher-mode))
    (should (eq (key-binding (kbd "C-c C-c")) #'epher-run))))

(ert-deftest epher-test/markdown-key/attach-arms-the-run-key-in-markdown ()
  "The markdown attach arms the documented run key (ticket #429).
After `epher-eglot-ensure-in-markdown' answers, `C-c C-c'
resolves to `epher-run' in that buffer, over markdown-mode's own
`C-c' commands, and the arming stays buffer-local: a markdown
buffer that never attached keeps markdown-mode's commands, so
markdown-mode's map is untouched.  The connect is stubbed; the
attach's gate and the key arming are the seam here, the real
connect has the full-path test."
  (skip-unless (epher-test--require-markdown-mode))
  (with-temp-buffer
    (insert "# notes\n\n```epher\nconst r = 5\n```\n")
    (markdown-mode)
    (should-not (eq (key-binding (kbd "C-c C-c")) #'epher-run))
    (cl-letf (((symbol-function 'eglot-ensure) (lambda ())))
      (epher-eglot-ensure-in-markdown))
    (should epher-markdown-run-mode)
    (should (eq (key-binding (kbd "C-c C-c")) #'epher-run))
    ;; off, markdown-mode's own commands return
    (epher-markdown-run-mode -1)
    (should-not (eq (key-binding (kbd "C-c C-c")) #'epher-run)))
  ;; a markdown buffer without the attach keeps markdown-mode's key
  (with-temp-buffer
    (insert "# prose only\n")
    (markdown-mode)
    (should (null epher-markdown-run-mode))
    (should-not (eq (key-binding (kbd "C-c C-c")) #'epher-run))))

(ert-deftest epher-test/markdown-key/run-command-accepts-a-fence-buffer ()
  "M-x epher-run keeps taking markdown fence buffers (ADR-0088
guard, ticket #429): the run gate admits the document, so without
a server it fails on the attach, never on the mode; prose-only
markdown still refuses."
  (skip-unless (epher-test--require-markdown-mode))
  (with-temp-buffer
    (insert "# notes\n\n```epher\nconst r = 5\n```\n")
    (markdown-mode)
    (let ((err (should-error (epher-run) :type 'user-error)))
      (should (string-match-p "not attached" (cadr err)))))
  (with-temp-buffer
    (insert "# prose only, no fence\n")
    (markdown-mode)
    (let ((err (should-error (epher-run) :type 'user-error)))
      (should (string-match-p "epher-mode buffer" (cadr err))))))

;;; Opening the graphs (pure, no server; the viewer is the boundary)

;; The seam is the platform viewer: `call-process' is the boundary the
;; saved files cross, `browse-url' the graphic-display route, and
;; `message' the honest fallback when no viewer exists.  The recorders
;; stand in for those boundaries (the #408 notice pattern); nothing
;; inside the run is mocked.

(defvar epher-test--launched nil)

(defmacro epher-test--with-viewer-capture (&rest body)
  "Run BODY with every viewer hand-off recorded, nothing opened.
`call-process' and `browse-url' land in `epher-test--launched' as
(PROGRAM ARG ...) lists, newest first; `message' lands in
`epher-test--notices'."
  (declare (indent 0))
  `(let ((epher-test--launched nil) (epher-test--notices nil))
     (cl-letf (((symbol-function 'call-process)
                (lambda (program &optional _infile _destination _display
                        &rest args)
                  (push (cons program args) epher-test--launched) 0))
               ((symbol-function 'browse-url)
                (lambda (url &rest _)
                  (push (cons "browse-url" (list url))
                        epher-test--launched)
                  nil))
               ((symbol-function 'message)
                (lambda (format &rest args)
                  (push (apply #'format format args)
                        epher-test--notices))))
       ,@body)))

(ert-deftest epher-test/open-graphs/macos-hands-the-files-to-open ()
  "macOS opens every saved graph through `open' (ticket #403).
Launch Services picks the default SVG viewer, and the route runs
on `system-type', not on the frame type: a terminal Emacs on a Mac
keeps the transcript's promise the same way a graphic one does."
  (let ((system-type 'darwin))
    (epher-test--with-viewer-capture
      (epher-run--open-graphs '("/c/epher/runs/one.svg" "/c/epher/runs/two.svg"))
      (should (equal (reverse epher-test--launched)
                     '(("open" "/c/epher/runs/one.svg")
                       ("open" "/c/epher/runs/two.svg"))))
      (should (null epher-test--notices)))))

;;; The graphic-display route (a desktop Linux keeps `browse-url')

(ert-deftest epher-test/open-graphs/graphic-display-keeps-browse-url ()
  "A graphic display outside macOS keeps the `browse-url' route
(ticket #403): the user's `browse-url-browser-function' decides
what opens there, exactly as before this ticket."
  (let ((system-type 'gnu/linux))
    (cl-letf (((symbol-function 'display-graphic-p)
               (lambda (&optional _frame) t))
              ((symbol-function 'browse-url-file-url)
               (lambda (path) (concat "file://" path))))
      (epher-test--with-viewer-capture
        (epher-run--open-graphs '("/c/epher/runs/one.svg"))
        (should (equal (reverse epher-test--launched)
                       '(("browse-url" "file:///c/epher/runs/one.svg"))))
        (should (null epher-test--notices))))))

;;; The desktop-terminal route (`xdg-open' inside DISPLAY/WAYLAND)

(ert-deftest epher-test/open-graphs/desktop-terminal-keeps-xdg-open ()
  "A terminal inside a desktop session keeps the `xdg-open' route
(ticket #403): the files go to the desktop directly, because
`browse-url' in -nw can fall back to the in-Emacs text browser,
which shows SVG files as raw source."
  (let ((system-type 'gnu/linux))
    (cl-letf (((symbol-function 'display-graphic-p)
               (lambda (&optional _frame) nil))
              ((symbol-function 'executable-find)
               (lambda (_command &optional _remote) "/usr/bin/xdg-open")))
      (let ((process-environment
             (cons "WAYLAND_DISPLAY=wayland-0" process-environment)))
        (epher-test--with-viewer-capture
          (epher-run--open-graphs '("/c/epher/runs/one.svg"))
          (should (equal (reverse epher-test--launched)
                         '(("xdg-open" "/c/epher/runs/one.svg"))))
          (should (null epher-test--notices)))))))

;;; The no-viewer fallback (the message names the files)

(ert-deftest epher-test/open-graphs/no-viewer-names-the-files ()
  "With no viewer available the echo area says so and names the
saved files (ticket #403): not the old Linux-centric \"no desktop
session\" line pointing at a directory, an honest notice that
works on every platform where the routes above came up empty."
  (let ((system-type 'gnu/linux))
    (cl-letf (((symbol-function 'display-graphic-p)
               (lambda (&optional _frame) nil))
              ((symbol-function 'executable-find)
               (lambda (_command &optional _remote) nil)))
      (epher-test--with-viewer-capture
        (epher-run--open-graphs
         '("/c/epher/runs/one.svg" "/c/epher/runs/two.svg"))
        (should (null epher-test--launched))
        (should (= (length epher-test--notices) 1))
        (let ((notice (car epher-test--notices)))
          (should (string-match-p "/c/epher/runs/one\\.svg" notice))
          (should (string-match-p "/c/epher/runs/two\\.svg" notice)))))))

;;; The full path (real server, real attach, real run command)

(defconst epher-test--graph-script "graph sin(x)\n"
  "One statement, one graph (ticket #403).
The server renders real SVG bytes (ticket #402); the client saves
the file into the run cache and hands it to the viewer.")

(defconst epher-test--full-script
  (concat "const r = 5\n"
          "r * 2\n"
          "{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24}\n"
          "r > 1\n"
          "nope +\n")
  "One script touching every pane tier.
The silent const (ADR-0080), the setup echo, the 24-element list
whose tail folds (four past the threshold of 20), the verdict that
becomes the run's answer, and the failure that keeps its own tier
(ADR-0079).")

(ert-deftest epher-test/full-path/graph-run-opens-the-saved-files ()
  "The whole graph path: server, run, save, viewer (ticket #403).
A graph script sends real SVG bytes (ticket #402), the client
saves each one into the run cache, and the viewer step then hands
exactly the saved paths to the platform viewer.  The route is
pinned to macOS's `open' so the test means the same thing on a
Linux CI as on a Mac; `call-process' stands in for the viewer and
records every hand-off, and the cache goes through
XDG_CACHE_HOME inside the test's temporary directory so the saved
files clean up with it."
  :tags '(:server)
  (skip-unless (file-executable-p epher-test--lsp-path))
  (epher-test--with-script epher-test--graph-script
    (let ((process-environment
           (cons (concat "XDG_CACHE_HOME=" epher-test--dir)
                 process-environment))
          (system-type 'darwin))
      (epher-test--with-viewer-capture
        (epher-run)
        ;; the viewer step was attempted once, through `open', with
        ;; the file the run actually saved
        (should (= (length epher-test--launched) 1))
        (let ((launch (car epher-test--launched)))
          (should (equal (car launch) "open"))
          (let ((path (cadr launch)))
            (should (string-match-p "epher/runs/run-" path))
            ;; the saved file is a real SVG, not an empty placeholder
            (should (file-exists-p path))
            (with-temp-buffer
              (insert-file-contents path)
              (should (string-match-p "<svg" (buffer-string))))
            ;; the transcript names the same file as the one opened
            (with-current-buffer
                (get-buffer (epher-run--buffer-name
                             epher-test--script-buffer))
              (should (epher-test--find-row
                       (regexp-quote (concat "  " path)))))))))))

(ert-deftest epher-test/full-path/run-buffer-transcript ()
  "The whole user path: server process, attach, run, run buffer.
Spawns the real epher-lsp, attaches eglot to an epher-mode buffer
the way `epher--maybe-start-lsp' would, sends the script through
`epher-run', and asserts what lands in the `*epher run*' buffer:
the transcript echoes, the pane tier faces, the answer mark, the
fold overlays.

The run itself goes through bare, no tolerance (ticket #401):
`epher-run' used to crash on every run at the invisibility-spec
install and this test shielded it with a condition-case; now any
error inside the run fails the test outright."
  :tags '(:server)
  (skip-unless (file-executable-p epher-test--lsp-path))
  (epher-test--with-script epher-test--full-script
    ;; the managed buffer carries the client's LSP surface: inlay
    ;; hints on (the inline answers), the server live
    (should (bound-and-true-p eglot-inlay-hints-mode))
    (should (eglot-current-server))
    (epher-run)
    (let ((run (get-buffer (epher-run--buffer-name
                            epher-test--script-buffer))))
      (should run)
      (with-current-buffer run
        (should (derived-mode-p 'epher-run-mode))
        (should (eq epher-run--script-buffer epher-test--script-buffer))
        ;; the header names the script, bold
        (let ((header (epher-test--find-row "epher run: script\\.epher")))
          (should header)
          (should (eq (get-text-property (car header) 'face) 'bold)))
        ;; every statement echoes its source, the silent const too
        (should (epher-test--find-row "\\`const r = 5\\'"))
        (should (epher-test--find-row "\\`r \\* 2\\'"))
        ;; the setup echo: dim tier
        (let ((setup (epher-test--find-row (regexp-quote "  = 10"))))
          (should setup)
          (should (eq (get-text-property (car setup) 'face)
                      'epher-run-setup-face))
          (should (equal (get-text-property (car setup) 'epher-verbatim)
                         "= 10")))
        ;; the answer: the verdict's value, bold, marked as the
        ;; answer (the tier the README promises under the point)
        (let ((answer (epher-test--find-row (regexp-quote "  true"))))
          (should answer)
          (should (eq (get-text-property (car answer) 'face)
                      'epher-run-answer-face))
          (should (eq (get-text-property (car answer) 'epher-answer) t))
          (should (equal (get-text-property (car answer) 'epher-verbatim)
                         "= true")))
        ;; the failure: its own tier, the raw message (ADR-0079)
        (let ((failure (epher-test--find-row
                        "parse error: unexpected end of input")))
          (should failure)
          (should (eq (get-text-property (car failure) 'face) 'error)))
        ;; the folded list: (+n more) on the head, the hidden tail
        ;; behind an overlay keyed to the fold toggle
        (should (epher-test--find-row (regexp-quote "(+4 more)")))
        (should (cl-some (lambda (overlay)
                           (eq (overlay-get overlay 'invisible)
                               'epher-run-fold))
                         (overlays-in (point-min) (point-max))))))))

(ert-deftest epher-test/full-path/run-completes-and-folds-toggle-cleanly ()
  "A run completes without a Lisp error and the pane works (ticket #401).
`epher-run' used to abort on every run: the fresh run buffer's
invisibility spec is the default t, not a sequence, so the fold
install's append raised.  The run here goes through bare, no
tolerance: no Lisp error, the point sits on the final answer row,
the long list's tail actually hides behind the fold, and the `t'
toggle unfolds and refolds it without error."
  :tags '(:server)
  (skip-unless (file-executable-p epher-test--lsp-path))
  (epher-test--with-script epher-test--full-script
    (epher-run)
    (let ((run (get-buffer (epher-run--buffer-name
                            epher-test--script-buffer))))
      (should run)
      (with-current-buffer run
        ;; the run reached its end: the fold spec installed as a
        ;; list naming the fold, not the default t
        (should (listp buffer-invisibility-spec))
        (should (memq 'epher-run-fold buffer-invisibility-spec))
        ;; the point landed on the final answer row
        (let ((answer (epher-test--find-row (regexp-quote "  true"))))
          (should answer)
          (should (= (line-beginning-position) (car answer)))
          (should (eq (get-text-property (car answer) 'epher-answer) t)))
        ;; the long list folds its tail, actually hidden on display
        (let ((tail (epher-test--find-row
                     (regexp-quote "  21, 22, 23, 24"))))
          (should tail)
          (should (eq (get-char-property (car tail) 'invisible)
                      'epher-run-fold))
          (should (invisible-p (car tail)))
          ;; `t' unfolds cleanly: the tail shows again
          (epher-run--toggle-fold)
          (should-not (memq 'epher-run-fold buffer-invisibility-spec))
          (should-not (invisible-p (car tail)))
          ;; and `t' folds it back
          (epher-run--toggle-fold)
          (should (memq 'epher-run-fold buffer-invisibility-spec))
          (should (invisible-p (car tail))))))))

(ert-deftest epher-test/full-path/two-scripts-keep-two-run-buffers ()
  "Two different scripts keep two reachable run buffers (ticket #408).
Running the second script must not replace the first transcript:
each script's results live in their own per-script buffer, and
re-running a script reuses its buffer instead of spawning
another."
  :tags '(:server)
  (skip-unless (file-executable-p epher-test--lsp-path))
  (epher-test--with-script "2 + 3\n"
    (let* ((second-file (expand-file-name "other.epher" epher-test--dir))
           (second-buffer
            (progn (with-temp-file second-file (insert "10 * 2\n"))
                   (find-file-noselect second-file))))
      (unwind-protect
          (let ((first-name
                 (epher-run--buffer-name epher-test--script-buffer))
                (second-name
                 (epher-run--buffer-name second-buffer)))
            ;; the second script attaches its own server, the way two
            ;; files attach in a session
            (with-current-buffer second-buffer
              (let ((epher-lsp-autostart nil))
                (epher-mode))
              (push (epher-test--attach) epher-test--servers))
            ;; run both scripts
            (with-current-buffer epher-test--script-buffer (epher-run))
            (with-current-buffer second-buffer (epher-run))
            (let ((first (get-buffer first-name))
                  (second (get-buffer second-name)))
              (should first)
              (should second)
              (should-not (eq first second))
              ;; each buffer carries its own script's transcript
              (with-current-buffer first
                (should (epher-test--find-row "epher run: script\\.epher"))
                (should (epher-test--find-row (regexp-quote "  = 5")))
                (should-not (epher-test--find-row (regexp-quote "  = 20"))))
              (with-current-buffer second
                (should (epher-test--find-row "epher run: other\\.epher"))
                (should (epher-test--find-row (regexp-quote "  = 20")))
                (should-not (epher-test--find-row (regexp-quote "  = 5")))))
            ;; re-running the same script reuses its buffer, no new one
            (let ((before (get-buffer first-name)))
              (with-current-buffer epher-test--script-buffer (epher-run))
              (should (eq (get-buffer first-name) before))
              (with-current-buffer before
                (should (epher-test--find-row (regexp-quote "  = 5"))))))
        (let ((kill-buffer-query-functions nil))
          (when (buffer-live-p second-buffer)
            (kill-buffer second-buffer)))))))

;;; The full path in markdown (real server, real attach, the key)

(defconst epher-test--markdown-doc
  (concat "# notes\n\n"
          "```epher\n"
          "const r = 5\n"
          "r * 2\n"
          "```\n\n"
          "Prose between the fences: only the fenced script runs\n"
          "(ADR-0088).\n\n"
          "```epher\n"
          "r * 4\n"
          "```\n")
  "A markdown document with two epher fences (ADR-0088).
The projection joins them into one script: the const and the
multiplication from the first fence, the follow-up from the
second, one answer at the end.")

(defun epher-test--attach-markdown ()
  "Attach eglot to the current markdown buffer, without a command loop.
The markdown twin of `epher-test--attach': the same direct
connect, the mode list and the language id the markdown attach
registers (ADR-0088).  Returns the server."
  (let* ((default-directory (file-name-directory buffer-file-name))
         (project (or (project-current)
                      (cons 'transient default-directory))))
    (eglot '(markdown-mode gfm-mode) project 'eglot-lsp-server
           (list epher-test--lsp-path) '("markdown")))
  (eglot--maybe-activate-editing-mode)
  (or (eglot-current-server)
      (ert-skip "eglot did not attach to the markdown buffer")))

(ert-deftest epher-test/full-path/markdown-keybinding-runs-the-fences ()
  "The documented key runs a markdown document's fences (ticket #429).
The real server attaches through `epher-eglot-ensure-in-markdown'
(the deferred connect runs directly here, as in the `epher-mode'
full-path tests), the buffer's `C-c C-c' resolves to `epher-run'
over markdown-mode's commands, invoking it projects both fences
into the per-script run pane, and `M-x epher-run' (the same
command, run directly) re-runs into that same pane."
  :tags '(:server)
  (skip-unless (file-executable-p epher-test--lsp-path))
  (skip-unless (epher-test--require-markdown-mode))
  (let* ((dir (make-temp-file "epher-ert-md" t))
         (file (expand-file-name "notes.md" dir))
         (buffer (progn (with-temp-file file (insert epher-test--markdown-doc))
                        (find-file-noselect file)))
         (servers nil))
    (unwind-protect
        (with-current-buffer buffer
          ;; the autostart path defers to post-command-hook, which
          ;; batch has none of; the attach command's own gate runs,
          ;; the connect is the direct one the epher-mode tests use
          (markdown-mode)
          (cl-letf (((symbol-function 'eglot-ensure)
                     (lambda () (push (epher-test--attach-markdown)
                                      servers))))
            (epher-eglot-ensure-in-markdown))
          (should (eglot-current-server))
          ;; the documented key, resolved and invoked: both fences
          ;; project into the per-script pane
          (should (eq (key-binding (kbd "C-c C-c")) #'epher-run))
          (call-interactively (key-binding (kbd "C-c C-c")))
          (let ((run (get-buffer (epher-run--buffer-name buffer))))
            (should run)
            (with-current-buffer run
              (should (derived-mode-p 'epher-run-mode))
              (should (epher-test--find-row "epher run: notes\\.md"))
              ;; the fences' statements echo in one pane: the silent
              ;; const echoes without rows (ADR-0080), the two
              ;; follow-ups carry the runs' tiers, the answer bold
              (should (epher-test--find-row "\\`const r = 5\\'"))
              (should (epher-test--find-row "\\`r \\* 2\\'"))
              (should (epher-test--find-row "\\`r \\* 4\\'"))
              (let ((setup (epher-test--find-row
                            (regexp-quote "  = 10"))))
                (should setup)
                (should (eq (get-text-property (car setup) 'face)
                            'epher-run-setup-face)))
              (let ((answer (epher-test--find-row
                             (regexp-quote "  = 20"))))
                (should answer)
                (should (eq (get-text-property (car answer) 'face)
                            'epher-run-answer-face))
                (should (eq (get-text-property (car answer)
                                               'epher-answer)
                            t))))
          ;; M-x epher-run is the same command: it re-runs into the
          ;; same per-script pane (ticket #429 regression guard)
          (with-current-buffer buffer (epher-run))
          (should (eq (get-buffer (epher-run--buffer-name buffer))
                      run))))
      (dolist (server servers)
        (ignore-errors (eglot-shutdown server)))
      (let ((kill-buffer-query-functions nil))
        (when (buffer-live-p buffer)
          (kill-buffer buffer))
        (dolist (b (buffer-list))
          (when (string-match-p "\\`\\*epher run" (buffer-name b))
            (ignore-errors (kill-buffer b))))
        (dolist (b (buffer-list))
          (when (string-match-p "\\`\\*EGLOT" (buffer-name b))
            (ignore-errors (kill-buffer b)))))
      (ignore-errors (delete-directory dir t)))))

;;; Local Variables:
;;; no-byte-compile: t
;;; End:

(provide 'test-epher)
;;; test-epher.el ends here
