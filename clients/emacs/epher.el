;;; epher.el --- Major mode for the epher scripting language -*- lexical-binding: t; -*-

;; Author: upyesp <upyesp@gmail.com>
;; Assisted-by: z.ai:GLM5.3
;; SPDX-License-Identifier: MIT
;; This file is distributed under the MIT License. The full text is in
;; the LICENSE file at the root of this repository.
;; Version: 0.9.46
;; Package-Requires: ((emacs "29.1"))
;; Keywords: languages
;; URL: https://github.com/upyesp/epher

;;; Commentary:

;; epher-mode is a major mode for the scripting language of the epher
;; calculator: you write ordinary math, with units that convert, and
;; every statement's answer appears inline, right next to the line
;; that produced it.
;;
;; `epher-mode' gives you:
;;
;; - baseline font-lock highlighting for .epher files: comments,
;;   strings, numbers, the twenty-one keywords, and number-adjacent units.
;;   The language server's semantic tokens are the exact rule; eglot
;;   does not consume them today.
;; - LSP through eglot (built into Emacs 29): live diagnostics, inline
;;   answers as inlay hints, hover signatures, completion with the
;;   shared snippets, and definition jumps via xref.  lsp-mode is
;;   registered as well.
;; - `C-c C-c' runs the whole script: the per-statement transcript
;;   lands in a per-script run buffer (`*epher run: SCRIPT*', one per
;;   script, so two scripts keep two transcripts), and every graph the
;;   script produced is saved as an SVG file and opened with the system
;;   viewer.  `g' in the results buffer re-runs, `q' closes it.
;;
;; Required prerequisite: the `epher-lsp' server binary.  Without it,
;; epher files only get highlighting; the inline answers, diagnostics,
;; and script runs all come from the server.  `epher-mode' says so once
;; per buffer, in the echo area, when it starts without the binary.
;; Download the build for
;; your operating system from the releases page; per-platform
;; instructions are in the README and on the epher website, in the Any
;; LSP client section of the IDE Extensions page:
;; <https://epher.org/ide.html#any-lsp>
;;
;; lsp-mode instead of eglot: lsp-mode is third-party and optional, so
;; epher never loads it.  With lsp-mode loaded, register the client
;; from your init file:
;;
;;   (with-eval-after-load 'lsp-mode
;;     (add-to-list 'lsp-language-id-configuration '(epher-mode . "epher"))
;;     (lsp-register-client
;;      (make-lsp-client
;;       :new-connection (lsp-stdio-connection (lambda () epher-server-program))
;;       :activation-fn (lsp-activate-on "epher")
;;       :server-id 'epher-lsp)))
;;
;; and set `epher-lsp-autostart' to nil so eglot does not start too.

;;; Code:

(require 'prog-mode)
;; eglot ships with Emacs 29.1, this package's floor: the require is
;; unconditional and `eglot-server-programs' is registered at load.
(require 'eglot)

(defgroup epher nil
  "The epher calculator language."
  :prefix "epher-"
  :group 'languages)

(defcustom epher-server-program '("epher-lsp")
  "Command that starts the epher language server.
A list of strings, argv style.  Required prerequisite for everything
beyond highlighting: download the binary for your operating system
from the epher releases page; see the README and the epher website's
IDE Extensions page (Any LSP client section)."
  :type '(repeat string)
  :group 'epher)

(defcustom epher-lsp-autostart t
  "Start eglot automatically in `epher-mode' buffers.
Only when the server program is found in the variable `exec-path'.  Set to nil
if you run the server through lsp-mode or start it yourself."
  :type 'boolean
  :group 'epher)

;; The twenty-one keywords of crates/core KEYWORDS, verbatim.
(defconst epher-keywords
  '("and" "break" "const" "continue" "def" "do" "else" "end" "for"
    "if" "in" "not" "or" "return" "share" "solve" "step" "then" "to"
    "while" "xor"))

(defvar epher-mode-syntax-table
  (let ((table (make-syntax-table prog-mode-syntax-table)))
    ;; "#" starts a line comment; newline ends it. The "//" and
    ;; "/* */" forms are font-lock keywords below.
    (modify-syntax-entry ?# "<" table)
    (modify-syntax-entry ?\n ">" table)
    ;; "\"" quotes strings; "\\" escapes.
    (modify-syntax-entry ?\" "\"" table)
    (modify-syntax-entry ?\\ "\\" table)
    ;; "_" is a word character: `x1' and `sin_x' stay whole.
    (modify-syntax-entry ?_ "w" table)
    table)
  "Syntax table for `epher-mode'.")

(defface epher-function-call-face
  '((t :inherit font-lock-function-name-face))
  "Face for names at call positions in `epher-mode'.
Looks identical to `font-lock-function-call-face', which Emacs 29
defines but does not declare as a variable, and
`font-lock-apply-highlight' evals the face field of every keyword
entry (Emacs 30 added the missing declaration)."
  :group 'epher)
;; The eval in `font-lock-apply-highlight' needs a variable binding
;; too, exactly as font-lock.el declares for its own faces.
(defvar epher-function-call-face 'epher-function-call-face)

(defvar epher-font-lock-keywords
  `(
    ;; Comments beyond the syntax table's "#": the other two forms
    ;; the lexer takes. Overriding so keywords inside never win.
    ("//.*$" 0 font-lock-comment-face t)
    ("/\\*.*?\\*/" 0 font-lock-comment-face t)
    ;; The twenty keywords.
    (,(regexp-opt epher-keywords 'symbols) . font-lock-keyword-face)
    ;; Statement commands (graph, graph3d, solar3d, save, table): not
    ;; grammar keywords, but a line opening with one is a shell-level
    ;; statement. The language server's statement-start rule is the
    ;; exact one; line start is the grammar's approximation.
    ("^[ \\t]*\\_<\\(graph3d\\|solar3d\\|graph\\|save\\|table\\)\\_>"
     1 font-lock-keyword-face)
    ;; Numbers: decimal, scientific, the 0b/0o/0x bases, and the
    ;; imaginary `i', `j', `k' suffix.
    ("\\_<\\(?:0[bB][01]+\\|0[oO][0-7]+\\|0[xX][0-9a-fA-F]+\\|[0-9]+\\(?:\\.[0-9]+\\)?\\(?:[eE][-+]?[0-9]+\\)?[ijk]?\\)\\_>"
     . font-lock-constant-face)
    ;; Units: an identifier immediately after a number (whitespace
    ;; between is the parser's adjacency rule). Conservative on
    ;; purpose -- a call right after a number slips through; the
    ;; server's semantic tokens are the exact rule.
    ("\\_<[0-9][ \t]+\\([a-zA-Z_][a-zA-Z_]*\\)\\_>"
     1 font-lock-type-face)
    ;; Calls: a name directly followed by a paren.
    ("\\_<\\([a-zA-Z_][a-zA-Z_0-9]*\\)\\_>[ \t]*("
     1 epher-function-call-face))
  "Conservative highlighting for `epher-mode'.
The language server's semantic tokens are the exact rule.")

(defvar-local epher--missing-server-noticed nil
  "Whether this buffer already saw the missing-server notice.
Once per script buffer: later mode activations and
commands stay quiet.")
;; a mode re-activation (revert-buffer) kills buffer-local variables;
;; the flag survives so the notice stays one per buffer
(put 'epher--missing-server-noticed 'permanent-local t)

(defun epher--maybe-start-lsp ()
  "Start eglot in an `epher-mode' buffer when wanted and possible.
Without the server binary on PATH, say so once per buffer
instead of degrading silently: the notice names the
binary, the features that stay inactive, and the install
instructions.  With `epher-lsp-autostart' off the user runs the
server another way, so no notice."
  (if (and epher-lsp-autostart
           (executable-find (car epher-server-program)))
      (eglot-ensure)
    (when (and epher-lsp-autostart
               (not epher--missing-server-noticed))
      (setq epher--missing-server-noticed t)
      (message "epher: %s not found; inline answers, diagnostics and runs are inactive here. Install it: https://epher.org/ide.html#any-lsp"
               (car epher-server-program)))))

(defvar epher-mode-map
  (let ((map (make-sparse-keymap)))
    (define-key map (kbd "C-c C-c") #'epher-run)
    map)
  "Keymap for `epher-mode'.")

;;;###autoload
(define-derived-mode epher-mode prog-mode "epher"
  "Major mode for epher calculator scripts.
Baseline highlighting comes from `epher-font-lock-keywords'; the
language server (eglot, Emacs 29+) adds diagnostics, inline
answers as inlay hints, hover, and completion."
  :syntax-table epher-mode-syntax-table
  (setq-local comment-start "# ")
  (setq-local comment-end "")
  (setq-local comment-start-skip "#+\\s-*")
  (setq-local font-lock-defaults '(epher-font-lock-keywords))
  (epher--maybe-start-lsp))

;;;###autoload
(add-to-list 'auto-mode-alist '("\\.epher\\'" . epher-mode))

;; The eglot server registration. The contact is read at activation,
;; so customizing `epher-server-program' is enough. Emacs 29's eglot
;; calls the contact with its `interactive' argument; Emacs 30 asks
;; the arity first. An optional argument satisfies both.
(add-to-list 'eglot-server-programs
             `(epher-mode . ,(lambda (&optional _interactive)
                               epher-server-program)))

;; The markdown half (ADR-0088): epher code fences inside a markdown
;; document are a script. The language server owns the understanding
;; it scans the client's text for epher-tagged fences, projects
;; them to one virtual script, and serves every feature in markdown
;; coordinates (crates/projection/src/markdown.rs). What stays local is the
;; activation gate: eglot attaches to markdown buffers only when the
;; user asks, and only when an epher fence with content is in the
;; buffer, so prose-only markdown stays untouched.

(defun epher--fence-run (line char)
  "The leading run of CHAR in LINE at least three long, or nil."
  ;; A backtick or tilde needs no escape in an elisp regexp; the
  ;; interval needs both backslashes.
  (and (string-match (format "%c\\{3,\\}" char) line)
       (match-string 0 line)))

(defun epher--fence-open (line)
  "The fence LINE opens, as a plist, or nil.
The server's opening rule (a deliberate copy,
`epher--markdown-has-epher-fence-p' documents the whole grammar):
up to three leading spaces, three or more of one fence character,
and a backtick info string may not contain a backtick."
  (let ((indent (if (string-match "\\` *" line) (match-string 0 line) "")))
    (when (<= (length indent) 3)
      (let* ((rest (substring line (length indent)))
             (marker (or (epher--fence-run rest ?`)
                         (epher--fence-run rest ?~))))
        (when marker
          (let ((ch (aref marker 0))
                (info (substring rest (length marker))))
            (when (or (eq ch ?~)
                      (not (string-match-p "`" info)))
              (list :char ch :length (length marker) :info info))))))))

(defun epher--fence-close-p (line char length)
  "Whether LINE closes a fence of CHAR at least LENGTH long:
same character, at least as long, and nothing else on the line."
  (let* ((indent (if (string-match "\\` *" line) (match-string 0 line) ""))
         (rest (substring line (length indent)))
         (marker (and (string-match (format "%c\\{%d,\\}" char length) rest)
                      (match-string 0 rest))))
    (and marker
         (eq (aref marker 0) char)
         (string-match-p "\\`[ \t]*\\'" (substring rest (length marker))))))

(defun epher--fence-first-word (info)
  "The first word of INFO: the language name."
  (if (string-match "\\`[ \t\r\n]*\\([^ \t\r\n]+\\)" info)
      (match-string 1 info)
    ""))

(defun epher--markdown-has-epher-fence-p ()
  "Whether the buffer carries one epher fence with content.
Mirrors the server's fence grammar exactly (a deliberate copy,
crates/projection/src/markdown.rs): up to three leading spaces, three or
more of one fence character, the info string's first word equal to
`epher' case-insensitively, a closing fence the same character at
least as long with nothing else on the line, and an unclosed fence
runs to end of file.  Fence lines inside another (non-epher) fence
are content, not fence lines, so the walk tracks the enclosing
fence."
  (let ((fence nil) (in-epher nil) (content nil))
    (save-excursion
      (save-restriction
        (widen)
        (goto-char (point-min))
        (catch 'epher-found
          (while (not (eobp))
            (let ((line (buffer-substring-no-properties
                         (line-beginning-position)
                         (line-end-position))))
              (cond
               ((null fence)
                (let ((open (epher--fence-open line)))
                  (when open
                    (setq fence (cons (plist-get open :char)
                                      (plist-get open :length))
                          in-epher (equal (downcase
                                           (epher--fence-first-word
                                            (plist-get open :info)))
                                          "epher")
                          content nil))))
               ((epher--fence-close-p line (car fence) (cdr fence))
                (when (and in-epher content)
                  (throw 'epher-found t))
                (setq fence nil in-epher nil))
               (t
                (when in-epher
                  (setq content t)))))
            (forward-line 1))
          ;; An unclosed epher fence runs its content to end of file.
          (and in-epher content))))))

;; The documented run key in markdown (ticket #429): markdown-mode
;; binds its own commands under its `C-c' prefix, and a markdown
;; buffer's keymaps are markdown-mode's, never `epher-mode-map', so
;; the `C-c C-c' an `epher-mode' buffer runs cannot reach `epher-run'
;; there.  A minor mode map outranks the major mode's, so the attach
;; arms a buffer-local one: on, the documented key runs the
;; document's fences; off, markdown-mode's own commands return.  The
;; mode is never global: markdown buffers without the attach keep
;; markdown-mode's bindings, and markdown-mode's map is never
;; touched.

(defvar epher-markdown-run-mode-map
  (let ((map (make-sparse-keymap)))
    (define-key map (kbd "C-c C-c") #'epher-run)
    map)
  "The run key's map in markdown buffers (ticket #429).
The one documented key, `C-c C-c', carried buffer-locally by
`epher-markdown-run-mode' so it outranks markdown-mode's own `C-c'
commands exactly while epher is attached.")

(define-minor-mode epher-markdown-run-mode
  "Put the documented run key to work in this markdown buffer.
The buffer-local companion of `epher-eglot-ensure-in-markdown'
(ADR-0088, ticket #429): markdown-mode binds its own commands
under `C-c C-c', so the key that runs an `epher-mode' script
reaches markdown-mode there and `M-x epher-run' is the only epher
route.  With this mode on, `C-c C-c' runs `epher-run' through the
document's epher fences; with it off, markdown-mode's own commands
return.

\\{epher-markdown-run-mode-map}"
  :lighter nil
  :keymap epher-markdown-run-mode-map)

;;;###autoload
(defun epher-eglot-ensure-in-markdown ()
  "Attach the epher language server to the current markdown buffer.
An explicit opt-in (ADR-0088): only this buffer is affected.  The
command refuses buffers without an epher fence with content, so
prose-only markdown never starts a server.  It also turns on
`epher-markdown-run-mode', the buffer-local mode that puts
`epher-run' on the documented `C-c C-c' key here: markdown-mode
binds its own commands under that key, so without the mode the
key reaches markdown-mode and `M-x epher-run' is the only epher
route.  With the server attached, this buffer gets the language
server's surface in markdown coordinates: live diagnostics,
inline answers as inlay hints, hover, completion, and the run
through the document's fences.  Requires `markdown-mode' (the
language id eglot sends (the buffer's mode name minus -mode) is
then exactly the \"markdown\" the server projects on)."
  (interactive)
  (unless (derived-mode-p 'markdown-mode)
    (user-error "This command attaches to a markdown-mode buffer"))
  (unless (epher--markdown-has-epher-fence-p)
    (user-error "No epher fence with content in this buffer"))
  (setq-local eglot-server-programs
              (cons (cons '(markdown-mode gfm-mode)
                          (lambda (&optional _interactive)
                            epher-server-program))
                    (default-value 'eglot-server-programs)))
  (epher-markdown-run-mode 1)
  (eglot-ensure))

;; The run (ADR-0069, decision 3: the text-first editors send the same
;; `epher/run' request the graphical clients use): the per-statement
;; transcript lands in the `*epher run*' buffer with the run's pane
;; presentation (ADR-0078) applied with Emacs's own means: the setup
;; echo dim, failures their own tier, verdict glyphs, matrix grids,
;; folded list tails, the answer bold under the cursor. Every plot
;; the script produced is written as an SVG file and opened with the
;; system viewer, the nvim pattern. `C-c C-c' runs; `g' re-runs,
;; `w' copies a row verbatim, `t' unfolds, `q' closes.

(defface epher-run-setup-face
  '((t :inherit shadow))
  "The dim face of the result pane's setup echo (ADR-0078)."
  :group 'epher)

(defface epher-run-answer-face
  '((t :inherit success :weight bold))
  "The emphasized face of the result pane's answer (ADR-0078 R4)."
  :group 'epher)

(defvar epher-run-mode-map
  (let ((map (make-sparse-keymap)))
    (define-key map "q" #'quit-window)
    (define-key map "g" #'epher-run--rerun)
    (define-key map "w" #'epher-run--copy-verbatim)
    (define-key map "t" #'epher-run--toggle-fold)
    map)
  "Keymap for `epher-run-mode'.")

(defvar-local epher-run--script-buffer nil
  "The `epher-mode' buffer the results in this buffer came from.")

(define-derived-mode epher-run-mode special-mode "epher-run"
  "The transcript of an `epher-run'.
Key bindings: \\{epher-run-mode-map}")

(defun epher-run--grid-body (grid hang)
  "Return GRID as padded grid rows (ADR-0078 R3).
Cells are padded to their column's width, columns joined with
two spaces, the wire prefix on the first row, the suffix on the
last, continuation rows indented HANG spaces."
  (let* ((rows (append (plist-get grid :cells) nil))
         (widths (append (plist-get grid :widths) nil))
         (prefix (or (plist-get grid :prefix) ""))
         (suffix (or (plist-get grid :suffix) "")))
    (if (null rows)
        (list (concat prefix suffix))
      (let ((out nil)
            (last (length rows))
            (i 1))
        (dolist (row rows (nreverse out))
          (let ((cells nil)
                (j 0))
            (dolist (cell (append row nil))
              (let ((w (or (nth j widths) (length cell))))
                (push (concat (make-string (max 0 (- w (length cell))) ?\s)
                              cell)
                      cells))
              (setq j (1+ j)))
            (push (concat (if (= i 1) prefix (make-string hang ?\s))
                          (mapconcat #'identity (nreverse cells) "  ")
                          (when (= i last) suffix))
                  out))
          (setq i (1+ i)))))))

(defun epher-run--list-body (list width hang)
  "Fold LIST at the threshold (ADR-0078 R3).
The shown elements with a (+n more) note, the hidden tail on its
own rows, wrapped on element boundaries to WIDTH, continuation
rows indented HANG spaces.  Returns (ROWS . TAIL-ROWS)."
  (let* ((elements (append (plist-get list :elements) nil))
         (hidden (or (plist-get list :hidden) 0))
         (shown-count (max 0 (- (length elements) hidden)))
         (shown nil)
         (i 0))
    (while (< i shown-count)
      (push (nth i elements) shown)
      (setq i (1+ i)))
    (let* ((note (if (> hidden 0) (format " (+%d more)" hidden) ""))
           (head (concat (or (plist-get list :prefix) "")
                         "{ " (mapconcat #'identity (nreverse shown) ", ") " }" note
                         (or (plist-get list :suffix) "")))
           (rows (list head))
           (tail-rows 0)
           (line nil))
      (while (< i (length elements))
        (let ((piece (nth i elements)))
          (cond
           ((null line)
            (setq line piece))
           ((<= (+ (length line) 2 (length piece)) (- width hang))
            (setq line (concat line ", " piece)))
           (t
            (push (concat (make-string hang ?\s) line) rows)
            (setq tail-rows (1+ tail-rows))
            (setq line piece))))
        (setq i (1+ i)))
      (when line
        (push (concat (make-string hang ?\s) line) rows)
        (setq tail-rows (1+ tail-rows)))
      (cons (nreverse rows) tail-rows))))

(defun epher-run--wrap-segments (segments width hang plain-text)
  "The terminal pane's wrap (ADR-0078 R2).
Over the wire's soft-break SEGMENTS: rows no wider than WIDTH,
continuation rows indented HANG spaces, breaks never inside a
number.  PLAIN-TEXT is the pane's display text, whose `= ' voice
the first segment may need to shed."
  (let* ((width (max width 8))
         (indent (make-string (min hang width) ?\s))
         (segs (append segments nil)))
    (when (and segs plain-text
               (not (string-prefix-p "= " plain-text))
               (string-prefix-p "= " (car segs)))
      ;; Prose shed the `= ' voice in the pane text; the segments
      ;; (from the verbatim display) keep it, so the first segment
      ;; sheds it too when the text does not carry it.
      (setcar segs (substring (car segs) 2)))
    (let ((rows nil)
          (current "")
          (has-content nil)
          (continuation nil))
      (dolist (seg segs)
        (dolist (word (split-string seg " " t))
          (let ((rest word))
            (while (> (length rest) 0)
              (when (and (not has-content) continuation (= (length current) 0))
                (setq current indent))
              (let* ((fresh (if (and (not has-content) continuation)
                                (- width (length indent))
                              width))
                     (budget (if has-content
                                 (- width (length current) 1)
                               fresh)))
                (when (< budget 1)
                  (setq budget 1))
                (let* ((len (length rest))
                       (take (cond ((<= len budget) len)
                                   ((<= len fresh) 0)
                                   (t budget))))
                  (cond
                   ((<= take 0)
                    (when has-content
                      (push current rows)
                      (setq current "" has-content nil))
                    (setq continuation t))
                   (t
                    (let ((tail (if (> len take) (substring rest take) "")))
                      (when has-content
                        (setq current (concat current " ")))
                      (setq current (concat current (substring rest 0 take)))
                      (setq has-content t)
                      (setq rest tail)
                      (when (> (length rest) 0)
                        (push current rows)
                        (setq current "" has-content nil)
                        (setq continuation t)))))))))))
      (when has-content
        (push current rows))
      (unless rows
        (push "" rows))
      (nreverse rows))))

(defun epher-run--pane-line-rows (pane width verbatim)
  "Return one wire presentation line's display rows, propertized.
PANE supplies the line and WIDTH bounds the wrap.  Faces ride
the tier (ADR-0078): the setup echo dims, a failure stays an
error (ADR-0079), a labeled result keeps the success color; the
verdict wears its glyph; a matrix renders as padded grid rows, a
long list folded with its hidden tail, a plain line wrapped at
the wire's soft-break segments, never mid-number.  VERBATIM
rides every row for copy and hover.  Returns (ROWS .
FOLD-COUNT), where FOLD-COUNT is the hidden tail sitting behind
the last rows."
  (let* ((kind (plist-get pane :kind))
         (face (cond ((string= kind "setup") 'epher-run-setup-face)
                     ((string= kind "error") 'error)
                     (t 'success)))
         (verdict (plist-get pane :verdict))
         (glyph (cond ((eq verdict t) "✓ ")
                      ((eq verdict :json-false) "✗ ")
                      (t "")))
         (fold-count 0)
         lines)
    (cond
     ((plist-get pane :grid)
      (setq lines (epher-run--grid-body (plist-get pane :grid) 2)))
     ((plist-get pane :list)
      (let ((pair (epher-run--list-body (plist-get pane :list) width 2)))
        (setq lines (car pair)
              fold-count (cdr pair))))
     (t
      (setq lines (epher-run--wrap-segments
                   (append (plist-get pane :segments) nil)
                   width 2 (plist-get pane :text)))))
    (let ((rows nil)
          (i 0)
          (tail-start (max 0 (- (length lines) fold-count))))
      (dolist (line lines (cons (nreverse rows) fold-count))
        (let* ((text (concat (when (= i 0) (concat "  " glyph)) line))
               (props (list 'face face 'epher-verbatim verbatim)))
          (unless (string= verbatim text)
            (setq props (append props (list 'help-echo verbatim))))
          (when (and (= i tail-start) (> fold-count 0))
            (setq props (append props (list 'epher-fold-count fold-count))))
          (push (apply #'propertize text props) rows))
        (setq i (1+ i))))))

(defun epher-run--statement-rows (statement width)
  "Return STATEMENT's display rows; WIDTH bounds the panes.
The run's presentation applies when it carries one, the verbatim
display alone otherwise (an older server).  Returns (ROWS .
ANSWER), ANSWER non-nil when the statement carries the run's
answer (ADR-0078 R4)."
  (let* ((display (plist-get statement :display))
         (presentation (plist-get statement :presentation))
         (err (eq (plist-get statement :error) t))
         (answer (and presentation (eq (plist-get presentation :answer) t)))
         (rows nil))
    (cond
     ;; The silent const (ADR-0080) binds without a display: no rows
     ;; at all, exactly as the graphical panes draw nothing.
     ((null display)
      (setq answer nil))
     ((and presentation (plist-get presentation :lines))
      (dolist (pane (append (plist-get presentation :lines) nil))
        (let ((pair (epher-run--pane-line-rows pane width display)))
          (setq rows (append rows (car pair))))))
     (t
      ;; No presentation: the verbatim display, as before. A failed
      ;; statement's text is its display (the run carries no `error: '
      ;; prefix; the shells add it when they print), so the failure
      ;; prints its message, its own tier (ADR-0079).
      (let ((text (concat "  " display)))
        (setq rows (list (propertize text
                                     'face (if err 'error 'success)
                                     'epher-verbatim display))))
      (setq answer nil)))
    (when (and answer rows)
      ;; The answer's own tier (ADR-0078 R4): bold under the point,
      ;; never the setup echo's dim, whatever line kind it rides in on.
      (setq rows (mapcar (lambda (row)
                           (propertize row 'epher-answer t
                                       'face 'epher-run-answer-face))
                         rows)))
    (cons rows answer)))

(defun epher-run--fold-spec-install ()
  "Name the fold in the current buffer's invisibility spec.
The fold tail is the run pane's only invisible text, so the
install always lands in a list that names the fold: an existing
spec keeps its members and gains the fold once, and the default t
a fresh buffer carries (not a sequence, which the raw append used
to trip over on every run) is replaced by the list."
  (if (listp buffer-invisibility-spec)
      (add-to-invisibility-spec 'epher-run-fold)
    (setq-local buffer-invisibility-spec '(epher-run-fold))))

(defun epher-run--toggle-fold ()
  "Show or hide the folded hidden list tails (ADR-0078 R3)."
  (interactive)
  (if (and (listp buffer-invisibility-spec)
           (memq 'epher-run-fold buffer-invisibility-spec))
      (setq-local buffer-invisibility-spec
                  (delq 'epher-run-fold buffer-invisibility-spec))
    (epher-run--fold-spec-install)))

(defun epher-run--copy-verbatim ()
  "Copy the verbatim output of the row at point.
The copy never sees the shaped text (ADR-0078's first rule)."
  (interactive)
  (let ((verbatim (get-text-property (line-beginning-position)
                                     'epher-verbatim)))
    (when (and verbatim (> (length verbatim) 0))
      (kill-new verbatim)
      (message "epher: copied the verbatim output"))))

;; browse-url is built in and autoloaded; the declaration keeps a
;; byte-compile quiet, not the runtime.
(declare-function browse-url-file-url "browse-url")

(defun epher--path-to-uri (path)
  "Return the LSP URI of PATH through the running eglot.
eglot 1.16 renamed the helper and Emacs 30 ships that rename;
Emacs 29.1's built-in eglot predates it and Emacs 30 keeps the old
name only as an obsolete alias, so this calls whichever exists."
  (if (fboundp 'eglot-path-to-uri)
      (funcall (symbol-function 'eglot-path-to-uri) path)
    (funcall (symbol-function 'eglot--path-to-uri) path)))

(defun epher-run--buffer-name (script-buffer)
  "The run buffer that carries SCRIPT-BUFFER's transcript.
The name follows the script, so two different
scripts keep two reachable transcripts while re-running one
script finds its own buffer again."
  (format "*epher run: %s*" (buffer-name script-buffer)))

(defun epher-run--rerun ()
  "Re-run the script that produced these results."
  (interactive)
  (if (buffer-live-p epher-run--script-buffer)
      (with-current-buffer epher-run--script-buffer (epher-run))
    (user-error "The script buffer is gone")))

(defun epher-run--open-graphs (paths)
  "Open the saved graph PATHS with the platform viewer.
macOS hands every file to `open': Launch Services
picks the default SVG viewer, and the route runs on `system-type'
rather than on the frame, so a terminal Emacs on a Mac keeps the
transcript's promise the same way a graphic one does.  A graphic
display outside macOS keeps the `browse-url' route: the user's
`browse-url-browser-function' decides what opens there."
  (when paths
    (cond
     ((eq system-type 'darwin)
      (dolist (path paths)
        (call-process "open" nil 0 nil path)))
     ((display-graphic-p)
      (dolist (path paths)
        (browse-url (browse-url-file-url path))))
     ((and (executable-find "xdg-open")
           (or (getenv "DISPLAY") (getenv "WAYLAND_DISPLAY")))
      ;; A terminal inside a desktop session: hand the files to the
      ;; desktop directly. `browse-url' in -nw can fall back to the
      ;; in-Emacs text browser, which shows SVG files as raw source.
      (dolist (path paths)
        (call-process "xdg-open" nil 0 nil path)))
     (t
      ;; No viewer anywhere: the run still succeeded and the files
      ;; still exist, so the notice names them instead of the old
      ;; Linux-centric failure (ticket #403).
      (message "epher: no viewer found; the graphs are saved at %s"
               (mapconcat #'identity paths ", "))))))

(defun epher-run ()
  "Run the current script through the language server.
Puts the per-statement transcript in a per-script run buffer
named by `epher-run--buffer-name', so two different scripts keep
two reachable transcripts while re-running the same
script reuses its buffer, and opens each plot the script produced
with the system viewer."
  (interactive)
  ;; ADR-0088: a markdown buffer runs too, once the user attached the
  ;; server with `epher-eglot-ensure-in-markdown' and the buffer
  ;; carries an epher fence with content, the same gate the attach
  ;; used.
  (unless (or (derived-mode-p 'epher-mode)
              (and (derived-mode-p 'markdown-mode)
                   (epher--markdown-has-epher-fence-p)))
    (user-error "This command runs in an epher-mode buffer"))
  (let ((server (eglot-current-server)))
    (unless server
      (user-error "The language server is not attached yet; try again in a moment"))
    ;; The method goes as a keyword: Emacs 29.3's jsonrpc nulls a
    ;; string method on the wire (fixed in 30), and the server would
    ;; never answer. The reply decodes as a plist with keyword keys
    ;; and vector arrays in every version.
    (let* ((script-buffer (current-buffer))
           (report (jsonrpc-request server :epher/run
                                    (list :textDocument
                                          (list :uri (epher--path-to-uri
                                                      buffer-file-name)))))
           (statements (append (plist-get report :statements) nil))
           (svgs (append (plist-get report :svgs) nil))
           (graph-paths
            (and svgs
                 (let* ((dir (expand-file-name
                              "epher/runs"
                              (or (getenv "XDG_CACHE_HOME") "~/.cache")))
                        (stamp (format-time-string "%Y%m%d-%H%M%S")))
                   (make-directory dir t)
                   (let ((paths nil) (index 0))
                     (dolist (svg svgs (nreverse paths))
                       (setq index (1+ index))
                       (let ((path (expand-file-name
                                    (format "run-%s-%d.svg" stamp index)
                                    dir)))
                         (with-temp-file path (insert svg))
                         (push path paths)))))))
           (run-buffer (get-buffer-create
                        (epher-run--buffer-name script-buffer))))
      ;; The window shows first: the rows wrap to the real pane width
      ;; (ADR-0078 R2), which only an open window knows.
      (pop-to-buffer run-buffer)
      (let* ((run-window (get-buffer-window run-buffer t))
             (width (or (and run-window (window-body-width run-window)) 78))
             (inhibit-read-only t)
             (fold-spans nil)
             (answer-line nil))
        (with-current-buffer run-buffer
          (erase-buffer)
          (insert (propertize (format "epher run: %s\n"
                                      (buffer-name script-buffer))
                              'face 'bold))
          (let ((line 1))
            (dolist (stmt statements)
              (let* ((source (plist-get stmt :source))
                     (pair (epher-run--statement-rows stmt width)))
                (insert source "\n")
                (setq line (1+ line))
                (dolist (row (car pair))
                  (setq line (1+ line))
                  (insert row "\n")
                  (let ((fold-count (get-text-property 0 'epher-fold-count row)))
                    (when fold-count
                      (push (cons (- line (1- fold-count)) fold-count)
                            fold-spans)))
                  (when (and (null answer-line)
                             (get-text-property 0 'epher-answer row))
                    (setq answer-line line)))))
            (when graph-paths
              (insert (format "\nGraphs (%d, each opened with the system viewer):\n"
                              (length graph-paths)))
              (dolist (path graph-paths)
                (insert "  " path "\n"))))
          (epher-run-mode)
          (setq-local epher-run--script-buffer script-buffer)
          ;; The hidden list tails hide behind an invisible overlay
          ;; (ADR-0078 R3); `t' unfolds, the way every fold opens.
          (dolist (span fold-spans)
            (let* ((beg (progn (goto-char (point-min))
                               (forward-line (1- (car span)))
                               (point)))
                   (end (progn (forward-line (1- (cdr span)))
                               (end-of-line)
                               (point)))
                   (overlay (make-overlay beg end)))
              (overlay-put overlay 'invisible 'epher-run-fold)))
          ;; A fresh buffer's spec is the default t, not a sequence;
          ;; either shape installs as a list that names the fold
          ;; (ticket #401).
          (epher-run--fold-spec-install)
          ;; The run's answer carries the weight (ADR-0078 R4/R5):
          ;; the point lands on it, so the pane opens at what matters.
          (when answer-line
            (goto-char (point-min))
            (forward-line (1- answer-line)))))
      (epher-run--open-graphs graph-paths))))

(provide 'epher)
;;; epher.el ends here
