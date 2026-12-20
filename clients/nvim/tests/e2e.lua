-- The server-backed end-to-end suite (ADR-0088): a markdown buffer
-- with epher fences against the real epher-lsp, plus the run pane
-- wiring on Neovim 0.12 and newer ('foldmethod' is window-local; a
-- vim.bo assignment throws there). Runner: clients/nvim/tests/run
-- sets EPH_TEST_LSP and EPH_PLUGIN_DIR.
local plugin_dir = vim.env.EPH_PLUGIN_DIR
local lsp = vim.env.EPH_TEST_LSP
if not plugin_dir or not lsp then
  print("FAIL: run this suite through clients/nvim/tests/run")
  os.exit(1)
end

vim.opt.runtimepath:append(plugin_dir)
local epher = require("epher")

local failures = 0
local function check(name, ok, extra)
  print((ok and "PASS " or "FAIL ") .. name .. (extra ~= nil and (": " .. tostring(extra)) or ""))
  if not ok then failures = failures + 1 end
end
local function wait_client(bufnr)
  local client = nil
  vim.wait(20000, function()
    client = vim.lsp.get_clients({ bufnr = bufnr, name = "epher" })[1]
    return client ~= nil
  end, 100)
  return client
end
local function request(client, bufnr, method, params)
  local result, done = nil, false
  client:request(method, params, function(_, r) result, done = r, true end, bufnr)
  vim.wait(15000, function() return done end, 50)
  return result
end

-- An isolated scratch directory per run.
local dir = vim.fs.normalize(vim.fn.tempname()) .. "-epher-nvim-tests"
vim.fn.mkdir(dir, "p")

-- setup({ markdown = false }) opts out entirely: a fenced markdown
-- buffer never sees a server, even one already open at setup time.
epher.setup({ cmd = { lsp }, markdown = false, pane = "split" })
local md = dir .. "/doc.md"
vim.fn.writefile({
  "# Demo", "",
  "```epher",
  "a = 6",
  "a * b",
  "a * 7",
  "```",
  "trailing prose",
}, md)
vim.cmd.edit(md)
local buf = vim.api.nvim_get_current_buf()
vim.bo[buf].filetype = "markdown"
vim.wait(2000, function() return false end)
check("markdown = false opts out", #vim.lsp.get_clients({ bufnr = buf, name = "epher" }) == 0)

-- The default (markdown on): the already-open buffer attaches through
-- setup's own catch-up loop, no filetype event needed.
epher.setup({ cmd = { lsp }, markdown = true, pane = "split" })
local client = wait_client(buf)
check("server attached to fenced markdown", client ~= nil)
if client == nil then
  print(string.format("e2e: %d failure(s)", failures))
  os.exit(1)
end

-- The attach enables inline answers where the build has them.
if vim.lsp.inlay_hint then
  local hints_on = vim.wait(3000, function()
    return vim.lsp.inlay_hint.is_enabled({ bufnr = buf })
  end, 100)
  check("attach enables inline answers", hints_on)
end

-- Diagnostics land in markdown coordinates: `b` is undefined on
-- markdown line 5 (lnum 4).
local diags_ok = vim.wait(20000, function() return #vim.diagnostic.get(buf) > 0 end, 100)
local diags = vim.diagnostic.get(buf)
check("diagnostics arrive inside markdown", diags_ok and #diags > 0, #diags)
check("diagnostic on markdown line 5 (lnum 4)", diags[1] and diags[1].lnum == 4, diags[1] and diags[1].lnum)

-- Two fences in one document answer as one session (the server test
-- mirror: crates/lsp/tests/markdown.rs).
local hints_md = dir .. "/hints.md"
vim.fn.writefile({
  "```epher", "a = 21", "```", "", "text between", "", "```epher", "a * 2", "```",
}, hints_md)
vim.cmd.edit(hints_md)
local hbuf = vim.api.nvim_get_current_buf()
vim.bo[hbuf].filetype = "markdown"
local hclient = wait_client(hbuf)
check("second document attaches", hclient ~= nil)
if hclient ~= nil then
  local hints = request(hclient, hbuf, "textDocument/inlayHint", {
    textDocument = { uri = vim.uri_from_bufnr(hbuf) },
    range = { start = { line = 0, character = 0 }, ["end"] = { line = 9, character = 0 } },
  })
  local labels = {}
  if type(hints) == "table" then
    for _, h in ipairs(hints) do
      local label = type(h.label) == "table" and h.label[1].value or tostring(h.label)
      labels[#labels + 1] = label .. "@" .. h.position.line
    end
  end
  local joined = table.concat(labels, " ")
  check("inline answers = 21/= 42 at their fence lines",
    joined:find("= 21") ~= nil and joined:find("= 42") ~= nil, joined)
end
vim.cmd("bprevious")

-- Hover on `a` (markdown line 4, first fence content line).
local hover = request(client, buf, "textDocument/hover", {
  textDocument = { uri = vim.uri_from_bufnr(buf) },
  position = { line = 3, character = 0 },
})
check("hover inside the fence", hover ~= nil and not vim.tbl_isempty(hover))

-- Completion inside the fence (markdown line 6, after `a * `).
local comp = request(client, buf, "textDocument/completion", {
  textDocument = { uri = vim.uri_from_bufnr(buf) },
  position = { line = 5, character = 5 },
})
local comp_items = comp and (comp.items or comp) or {}
check("completion inside the fence", #comp_items > 0, #comp_items)

-- Semantic tokens arrive; the editor renders them itself.
local toks = request(client, buf, "textDocument/semanticTokens/full", {
  textDocument = { uri = vim.uri_from_bufnr(buf) },
})
check("semantic tokens served",
  toks ~= nil and toks.data ~= nil and #toks.data > 0, toks and toks.data and #toks.data)

-- The run request answers with statements anchored to the
-- document's own lines (the whole markdown spans lines 1..8).
local runres = request(client, buf, "epher/run", {
  textDocument = { uri = vim.uri_from_bufnr(buf) },
})
local run_ok = runres ~= nil and runres.statements ~= nil and #runres.statements > 0
check("epher/run serves markdown runs", run_ok, runres and runres.statements and #runres.statements)
if run_ok then
  local anchored = true
  for _, st in ipairs(runres.statements) do
    if st.line and st.line > 8 then anchored = false end
  end
  check("run statements anchored to markdown lines", anchored)
end

-- :EpherRun opens the pane and finishes its wiring. The regression
-- here: 'foldmethod' is window-local, and the old vim.bo assignment
-- threw on Neovim 0.12 before the pane's variables, mappings, and
-- highlight tiers were set.
vim.api.nvim_win_set_cursor(0, { 4, 2 })
epher.run()
local pane_buf, pane_win, pane_text
vim.wait(8000, function()
  for _, b in ipairs(vim.api.nvim_list_bufs()) do
    local nm = vim.api.nvim_buf_get_name(b)
    if nm:find("epher results: doc%.md") then
      pane_buf = b
      pane_text = table.concat(vim.api.nvim_buf_get_lines(b, 0, -1, false), "\n")
      return pane_text ~= ""
    end
  end
  return false
end, 100)
check("run pane opened for the markdown buffer", pane_buf ~= nil)
check("pane shows the answer 42", pane_text ~= nil and pane_text:find("42") ~= nil)
if pane_buf ~= nil then
  pane_win = vim.fn.win_findbuf(pane_buf)[1]
  check("pane carries the source-line variable",
    vim.b[pane_buf].epher_src_lines ~= nil)
  check("pane carries the <CR> jump mapping",
    vim.api.nvim_buf_call(pane_buf, function() return vim.fn.maparg("<CR>", "n", false, false) end) ~= "")
  check("'foldmethod' set on the pane window (no 0.12 throw)",
    pane_win ~= nil and vim.wo[pane_win].foldmethod == "manual",
    pane_win and vim.wo[pane_win].foldmethod)
end

-- The same wiring on a plain .epher run (the old throw was not
-- markdown-specific).
local script = dir .. "/plain.epher"
vim.fn.writefile({ "b = 5", "b * 2" }, script)
vim.cmd.edit(script)
local sbuf = vim.api.nvim_get_current_buf()
vim.bo[sbuf].filetype = "epher"
wait_client(sbuf)
vim.api.nvim_win_set_cursor(0, { 1, 0 })
epher.run()
local spane_buf, spane_win
vim.wait(8000, function()
  for _, b in ipairs(vim.api.nvim_list_bufs()) do
    if vim.api.nvim_buf_get_name(b):find("epher results: plain%.epher") then
      spane_buf = b
      return table.concat(vim.api.nvim_buf_get_lines(b, 0, -1, false), "\n") ~= ""
    end
  end
  return false
end, 100)
check(".epher run fills its pane", spane_buf ~= nil
  and tostring(table.concat(vim.api.nvim_buf_get_lines(spane_buf, 0, -1, false), "\n")):find("10") ~= nil)
if spane_buf ~= nil then
  spane_win = vim.fn.win_findbuf(spane_buf)[1]
  check(".epher pane wiring intact",
    vim.b[spane_buf].epher_src_lines ~= nil
    and spane_win ~= nil and vim.wo[spane_win].foldmethod == "manual")
end

-- Prose-only markdown never attaches and never runs.
local prose_dir = dir .. "/plain"
vim.fn.mkdir(prose_dir, "p")
local prose = prose_dir .. "/notes.md"
vim.fn.writefile({ "# Readme", "", "just prose" }, prose)
vim.cmd.edit(prose)
local pbuf = vim.api.nvim_get_current_buf()
vim.bo[pbuf].filetype = "markdown"
vim.wait(2500, function() return false end)
check("prose-only markdown never attaches",
  #vim.lsp.get_clients({ bufnr = pbuf, name = "epher" }) == 0)
local refused = false
vim.notify = function(msg)
  refused = refused or tostring(msg):find("not an epher script") ~= nil
end
epher.run()
vim.wait(500, function() return false end)
check("run refuses prose-only markdown", refused)

print("")
print(string.format("e2e: %d failure(s)", failures))
os.exit(failures == 0 and 0 or 1)
